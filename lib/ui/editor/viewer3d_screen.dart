import 'dart:math' as math;
import 'dart:typed_data';

import 'package:flutter/gestures.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/model/colors.dart';
import '../../core/native/cad_engine.dart';
import '../../core/scene/scene_decoder.dart';
import '../../viewer/cad_painter.dart' show segmentsPath;
import '../theme.dart';
import '../../l10n/i18n.dart';

/// Projenin 3B tel kafes görünümü: Z değerleri, kalınlık, 3B yüzler ve ağlar.
class Viewer3DScreen extends StatefulWidget {
  final CadEngine engine;
  final String title;
  final bool dark;
  const Viewer3DScreen({super.key, required this.engine, required this.title, required this.dark});

  @override
  State<Viewer3DScreen> createState() => _Viewer3DScreenState();
}

class _Viewer3DScreenState extends State<Viewer3DScreen> {
  Wire3D? _wire;
  String? _error;
  double _yaw = -math.pi / 4; // Z etrafında
  double _pitch = math.pi / 5; // yatay düzleme göre
  double _zoom = 1;
  Offset _pan = Offset.zero;
  bool _perspective = true;
  double _zScale = 1;
  double _lastScale = 1;
  Offset? _last;

  @override
  void initState() {
    super.initState();
    widget.engine.wire().then((w) {
      if (mounted) setState(() => _wire = w);
    }).catchError((Object e) {
      if (mounted) setState(() => _error = '$e');
    });
  }

  void _preset(double yaw, double pitch) => setState(() {
        _yaw = yaw;
        _pitch = pitch;
        _pan = Offset.zero;
        _zoom = 1;
      });

  @override
  Widget build(BuildContext context) {
    final w = _wire;
    return Scaffold(
      appBar: AppBar(
        title: Text(trf('3B · {0}', [widget.title]), overflow: TextOverflow.ellipsis),
        actions: [
          IconButton(
            tooltip: _perspective ? tr('Paralel görünüm') : tr('Perspektif'),
            onPressed: () => setState(() => _perspective = !_perspective),
            icon: Icon(_perspective ? Icons.blur_on : Icons.grid_on),
          ),
          IconButton(tooltip: tr('Sığdır'), onPressed: () => _preset(_yaw, _pitch), icon: const Icon(Icons.fit_screen_outlined)),
        ],
      ),
      body: _error != null
          ? Center(child: Text(_error!, style: const TextStyle(color: CG.danger)))
          : w == null
              ? const Center(child: CircularProgressIndicator())
              : Column(children: [
                  if (!w.has3d)
                    Container(
                      width: double.infinity,
                      color: CG.warning.withValues(alpha: 0.12),
                      padding: const EdgeInsets.all(12),
                      child: Text(
                        tr('Bu çizimde yükseklik (Z), kalınlık veya 3B yüz bilgisi yok; çizim düz olarak gösteriliyor.'),
                        style: TextStyle(color: CG.warning, fontSize: 13),
                      ),
                    ),
                  Expanded(
                    child: Listener(
                      onPointerSignal: (e) {
                        if (e is PointerScrollEvent) {
                          setState(() => _zoom = (_zoom * math.pow(1.0015, -e.scrollDelta.dy)).clamp(0.05, 200));
                        }
                      },
                      child: GestureDetector(
                        onScaleStart: (d) {
                          _last = d.localFocalPoint;
                          _lastScale = 1;
                        },
                        onScaleUpdate: (d) {
                          final delta = d.localFocalPoint - (_last ?? d.localFocalPoint);
                          _last = d.localFocalPoint;
                          setState(() {
                            if (d.pointerCount >= 2) {
                              _zoom = (_zoom * d.scale / _lastScale).clamp(0.05, 200);
                              _lastScale = d.scale;
                              _pan += delta;
                            } else {
                              _yaw -= delta.dx * 0.008;
                              _pitch = (_pitch + delta.dy * 0.008).clamp(-math.pi / 2, math.pi / 2);
                            }
                          });
                        },
                        child: CustomPaint(
                          size: Size.infinite,
                          painter: _WirePainter(w, _yaw, _pitch, _zoom, _pan, _perspective, _zScale, widget.dark),
                        ),
                      ),
                    ),
                  ),
                  Container(
                    color: CG.surface,
                    padding: const EdgeInsets.fromLTRB(8, 8, 8, 4),
                    child: SafeArea(
                      top: false,
                      child: Column(children: [
                        SingleChildScrollView(
                          scrollDirection: Axis.horizontal,
                          child: Row(children: [
                            _chip(tr('İzometrik'), () => _preset(-math.pi / 4, math.pi / 5)),
                            _chip(tr('Üst'), () => _preset(0, math.pi / 2)),
                            _chip(tr('Ön'), () => _preset(0, 0)),
                            _chip(tr('Sağ'), () => _preset(-math.pi / 2, 0)),
                            _chip(tr('Arka'), () => _preset(math.pi, 0)),
                          ]),
                        ),
                        Row(children: [
                          const SizedBox(width: 8),
                          Text(tr('Z ölçeği'), style: TextStyle(color: CG.textDim, fontSize: 13)),
                          Expanded(
                            child: Slider(
                              value: _zScale,
                              min: 0,
                              max: 10,
                              divisions: 40,
                              label: trf('{0}×', [fmtNum(_zScale, 2)]),
                              onChanged: (v) => setState(() => _zScale = v),
                            ),
                          ),
                          Text(trf('{0} kenar', [w.count]), style: const TextStyle(color: CG.textDim, fontSize: 12)),
                          const SizedBox(width: 8),
                        ]),
                      ]),
                    ),
                  ),
                ]),
    );
  }

  Widget _chip(String l, VoidCallback f) => Padding(
        padding: const EdgeInsets.symmetric(horizontal: 4),
        child: ActionChip(
          label: Text(l),
          onPressed: f,
          backgroundColor: CG.card,
          side: const BorderSide(color: CG.border),
        ),
      );
}

class _WirePainter extends CustomPainter {
  final Wire3D w;
  final double yaw, pitch, zoom;
  final Offset pan;
  final bool perspective;
  final double zScale;
  final bool dark;
  _WirePainter(this.w, this.yaw, this.pitch, this.zoom, this.pan, this.perspective, this.zScale, this.dark);

  @override
  void paint(Canvas canvas, Size size) {
    canvas.drawRect(Offset.zero & size, Paint()..color = dark ? CG.canvasDark : CG.canvasLight);
    if (w.count == 0) return;
    final radius = math.max(1e-9,
        0.5 * math.sqrt(w.sizeX * w.sizeX + w.sizeY * w.sizeY + w.sizeZ * w.sizeZ * zScale * zScale));
    final fit = math.min(size.width, size.height) * 0.45 / radius * zoom;
    final cy = math.cos(yaw), sy = math.sin(yaw), cp = math.cos(pitch), sp = math.sin(pitch);
    final cx0 = size.width / 2 + pan.dx, cy0 = size.height / 2 + pan.dy;
    final camDist = radius * 3.2;
    final segs = w.segs;
    final n = w.count;
    // Renklere göre grupla
    final groups = <int, List<int>>{};
    for (var i = 0; i < n; i++) {
      (groups[w.colors[i]] ??= <int>[]).add(i);
    }
    final paint = Paint()
      ..strokeWidth = 0
      ..style = PaintingStyle.stroke;
    for (final e in groups.entries) {
      final idx = e.value;
      final out = Float32List(idx.length * 4);
      var k = 0;
      for (final i in idx) {
        for (var j = 0; j < 2; j++) {
          final o = i * 6 + j * 3;
          final x = segs[o], y = segs[o + 1], z = segs[o + 2] * zScale;
          // yaw (Z), sonra pitch (X ekseni)
          final x1 = x * cy - y * sy;
          final y1 = x * sy + y * cy;
          final sY = y1 * sp + z * cp; // ekranda yukarı
          final depth = y1 * cp - z * sp; // ekrandan içeri
          var f = fit;
          if (perspective) f = fit * camDist / math.max(camDist + depth, radius * 0.05);
          out[k++] = cx0 + x1 * f;
          out[k++] = cy0 - sY * f;
        }
      }
      paint.color = Color(resolveForeground(e.key, dark));
      canvas.drawPath(segmentsPath(out), paint);
    }
    // eksen göstergesi
    final o = Offset(44, size.height - 44);
    void axis(double x, double y, double z, Color c, String l) {
      final x1 = x * cy - y * sy, y1 = x * sy + y * cy;
      final e = o + Offset(x1 * 28, -(y1 * sp + z * cp) * 28);
      canvas.drawLine(o, e, Paint()
        ..color = c
        ..strokeWidth = 2);
      final tp = TextPainter(
          text: TextSpan(text: l, style: TextStyle(color: c, fontSize: 11, fontWeight: FontWeight.w700)),
          textDirection: TextDirection.ltr)
        ..layout();
      tp.paint(canvas, e + const Offset(2, -6));
    }

    axis(1, 0, 0, const Color(0xFFFF5C6C), 'X');
    axis(0, 1, 0, const Color(0xFF19C37D), 'Y');
    axis(0, 0, 1, const Color(0xFF2F8CFF), 'Z');
  }

  @override
  bool shouldRepaint(covariant _WirePainter o) => true;
}
