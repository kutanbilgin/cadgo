import 'dart:typed_data';

import 'package:material_ui/material_ui.dart';

import '../core/geometry/curves.dart';
import '../core/geometry/geometry.dart';
import '../core/model/colors.dart';
import '../core/model/document.dart';
import '../services/document_loader.dart';
import '../viewer/cad_view.dart';

class ViewerScreen extends StatefulWidget {
  final String fileName;
  final Future<Uint8List> Function() readBytes;
  const ViewerScreen({super.key, required this.fileName, required this.readBytes});

  @override
  State<ViewerScreen> createState() => _ViewerScreenState();
}

enum _Tool { pan, measure }

class _ViewerScreenState extends State<ViewerScreen> {
  LoadedDrawing? _drawing;
  Object? _error;
  List<bool> _keyVisible = [];
  bool _dark = true;
  _Tool _tool = _Tool.pan;
  final List<Vec2> _measure = [];
  final _controller = CadViewController();

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    try {
      final bytes = await widget.readBytes();
      final d = await loadDrawing(bytes);
      if (!mounted) return;
      setState(() {
        _drawing = d;
        _keyVisible = d.scene.computeKeyVisibility();
      });
    } catch (e) {
      if (!mounted) return;
      setState(() => _error = e);
    }
  }

  void _refreshVisibility() {
    setState(() => _keyVisible = _drawing!.scene.computeKeyVisibility());
  }

  @override
  Widget build(BuildContext context) {
    return Scaffold(
      backgroundColor: _dark ? const Color(0xFF1E2228) : Colors.white,
      appBar: AppBar(
        title: Text(widget.fileName, overflow: TextOverflow.ellipsis),
        actions: [
          if (_drawing != null)
            IconButton(
              tooltip: 'Çizim bilgisi',
              icon: const Icon(Icons.info_outline),
              onPressed: _showInfo,
            ),
        ],
      ),
      body: _body(),
      bottomNavigationBar: _drawing == null ? null : _toolbar(),
    );
  }

  Widget _body() {
    if (_error != null) {
      return Center(
        child: Padding(
          padding: const EdgeInsets.all(24),
          child: Column(mainAxisSize: MainAxisSize.min, children: [
            Icon(Icons.error_outline, size: 56, color: Colors.orange.shade400),
            const SizedBox(height: 16),
            Text('$_error',
                textAlign: TextAlign.center,
                style: TextStyle(color: _dark ? Colors.white70 : Colors.black87, fontSize: 16)),
            const SizedBox(height: 24),
            FilledButton(onPressed: () => Navigator.pop(context), child: const Text('Geri dön')),
          ]),
        ),
      );
    }
    final d = _drawing;
    if (d == null) {
      return const Center(
        child: Column(mainAxisSize: MainAxisSize.min, children: [
          CircularProgressIndicator(),
          SizedBox(height: 16),
          Text('Çizim açılıyor…', style: TextStyle(color: Colors.white70)),
        ]),
      );
    }
    return Stack(children: [
      Positioned.fill(
        child: CadView(
          scene: d.scene,
          dark: _dark,
          keyVisible: _keyVisible,
          controller: _controller,
          overlayPoints: _measure,
          onTapWorld: _tool == _Tool.measure ? _addMeasurePoint : null,
        ),
      ),
      if (_tool == _Tool.measure) Positioned(left: 12, right: 12, top: 12, child: _measurePanel()),
    ]);
  }

  void _addMeasurePoint(Vec2 p) => setState(() => _measure.add(p));

  String _fmt(double v) {
    final a = v.abs();
    if (a >= 1000) return v.toStringAsFixed(1);
    if (a >= 1) return v.toStringAsFixed(3);
    return v.toStringAsPrecision(4);
  }

  Widget _measurePanel() {
    final units = insUnitsName(_drawing!.doc.insUnits);
    String text;
    if (_measure.isEmpty) {
      text = 'Ölçmek için çizimde noktalara dokunun';
    } else if (_measure.length == 1) {
      text = 'İkinci noktaya dokunun';
    } else {
      var total = 0.0;
      for (var i = 1; i < _measure.length; i++) {
        total += _measure[i].distanceTo(_measure[i - 1]);
      }
      final last = _measure[_measure.length - 1] - _measure[_measure.length - 2];
      final ang = normalizeAngle(last.angle) * 180 / 3.141592653589793;
      final lines = <String>[
        'Son parça: ${_fmt(last.length)}   Açı: ${ang.toStringAsFixed(2)}°',
        'ΔX: ${_fmt(last.x)}   ΔY: ${_fmt(last.y)}',
        if (_measure.length > 2) 'Toplam uzunluk: ${_fmt(total)}',
        if (_measure.length > 2) 'Alan: ${_fmt(polygonArea(_measure).abs())}',
      ];
      text = lines.join('\n');
    }
    return Card(
      color: const Color(0xEE263238),
      child: Padding(
        padding: const EdgeInsets.fromLTRB(16, 10, 8, 10),
        child: Row(children: [
          const Icon(Icons.straighten, color: Colors.orangeAccent),
          const SizedBox(width: 12),
          Expanded(
            child: Text('$text\nBirim: $units',
                style: const TextStyle(color: Colors.white, height: 1.35)),
          ),
          IconButton(
            tooltip: 'Temizle',
            icon: const Icon(Icons.delete_outline, color: Colors.white70),
            onPressed: () => setState(_measure.clear),
          ),
        ]),
      ),
    );
  }

  Widget _toolbar() {
    final fg = _dark ? Colors.white : Colors.black87;
    Widget btn(IconData icon, String label, VoidCallback onTap, {bool active = false}) {
      return Expanded(
        child: InkWell(
          onTap: onTap,
          child: Padding(
            padding: const EdgeInsets.symmetric(vertical: 8),
            child: Column(mainAxisSize: MainAxisSize.min, children: [
              Icon(icon, color: active ? Colors.orangeAccent : fg),
              const SizedBox(height: 2),
              Text(label,
                  style: TextStyle(fontSize: 11, color: active ? Colors.orangeAccent : fg)),
            ]),
          ),
        ),
      );
    }

    return Material(
      color: _dark ? const Color(0xFF15181C) : const Color(0xFFF2F2F2),
      child: SafeArea(
        top: false,
        child: Row(children: [
          btn(Icons.fit_screen, 'Sığdır', _controller.zoomExtents),
          btn(Icons.layers_outlined, 'Katmanlar', _showLayers),
          btn(Icons.straighten, 'Ölç', () {
            setState(() {
              _tool = _tool == _Tool.measure ? _Tool.pan : _Tool.measure;
              _measure.clear();
            });
          }, active: _tool == _Tool.measure),
          btn(_dark ? Icons.light_mode_outlined : Icons.dark_mode_outlined, 'Zemin',
              () => setState(() => _dark = !_dark)),
        ]),
      ),
    );
  }

  void _showLayers() {
    final scene = _drawing!.scene;
    final order = List<int>.generate(scene.layers.length, (i) => i)
      ..sort((a, b) => scene.layers[a].name.toLowerCase().compareTo(scene.layers[b].name.toLowerCase()));
    showModalBottomSheet(
      context: context,
      isScrollControlled: true,
      showDragHandle: true,
      builder: (ctx) => StatefulBuilder(builder: (ctx, setSheet) {
        void setAll(bool v) {
          for (final l in scene.layers) {
            if (!l.frozen) l.visible = v;
          }
          _refreshVisibility();
          setSheet(() {});
        }

        return DraggableScrollableSheet(
          expand: false,
          initialChildSize: 0.6,
          maxChildSize: 0.95,
          builder: (ctx, scroll) => Column(children: [
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 16),
              child: Row(children: [
                Text('Katmanlar (${scene.layers.length})',
                    style: Theme.of(ctx).textTheme.titleMedium),
                const Spacer(),
                TextButton(onPressed: () => setAll(true), child: const Text('Tümü açık')),
                TextButton(onPressed: () => setAll(false), child: const Text('Tümü kapalı')),
              ]),
            ),
            Expanded(
              child: ListView.builder(
                controller: scroll,
                itemCount: order.length,
                itemBuilder: (ctx, i) {
                  final l = scene.layers[order[i]];
                  final c = resolveForeground(l.color, true);
                  return SwitchListTile(
                    dense: true,
                    secondary: Container(
                      width: 18,
                      height: 18,
                      decoration: BoxDecoration(
                          color: Color(c),
                          border: Border.all(color: Colors.grey),
                          borderRadius: BorderRadius.circular(3)),
                    ),
                    title: Text(l.name),
                    subtitle: l.frozen ? const Text('Dondurulmuş') : null,
                    value: l.visible,
                    onChanged: l.frozen
                        ? null
                        : (v) {
                            l.visible = v;
                            _refreshVisibility();
                            setSheet(() {});
                          },
                  );
                },
              ),
            ),
          ]),
        );
      }),
    );
  }

  void _showInfo() {
    final d = _drawing!;
    final doc = d.doc;
    final stats = doc.entityStats().entries.toList()..sort((a, b) => b.value.compareTo(a.value));
    final ext = d.scene.extents;
    showModalBottomSheet(
      context: context,
      isScrollControlled: true,
      showDragHandle: true,
      builder: (ctx) => DraggableScrollableSheet(
        expand: false,
        initialChildSize: 0.6,
        builder: (ctx, scroll) => ListView(controller: scroll, padding: const EdgeInsets.all(16), children: [
          Text('Çizim bilgisi', style: Theme.of(ctx).textTheme.titleLarge),
          const SizedBox(height: 8),
          _info('Dosya', widget.fileName),
          _info('Sürüm', '${doc.versionName} (${doc.version})'),
          _info('Birim', insUnitsName(doc.insUnits)),
          _info('Kod sayfası', doc.codepage),
          _info('Katman', '${doc.layers.length}'),
          _info('Blok', '${doc.blocks.values.where((b) => !b.isAnonymous).length}'),
          _info('Nesne', '${doc.entities.length}'),
          _info('Kapsam', '${_fmt(ext.width)} × ${_fmt(ext.height)}'),
          _info('Çizgi parçası', '${d.scene.segmentTotal}'),
          _info('Okuma / hazırlama', '${d.parseTime.inMilliseconds} ms / ${d.buildTime.inMilliseconds} ms'),
          const Divider(),
          Text('Nesne türleri', style: Theme.of(ctx).textTheme.titleMedium),
          for (final e in stats) _info(e.key, '${e.value}'),
          if (doc.warnings.isNotEmpty) ...[
            const Divider(),
            Text('Uyarılar (${doc.warnings.length})', style: Theme.of(ctx).textTheme.titleMedium),
            for (final w in doc.warnings.take(50)) Text('• $w', style: const TextStyle(fontSize: 12)),
          ],
        ]),
      ),
    );
  }

  Widget _info(String k, String v) => Padding(
        padding: const EdgeInsets.symmetric(vertical: 3),
        child: Row(children: [
          SizedBox(width: 150, child: Text(k, style: const TextStyle(color: Colors.grey))),
          Expanded(child: Text(v)),
        ]),
      );
}
