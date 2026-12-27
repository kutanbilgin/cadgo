import 'dart:async';
import 'dart:math' as math;
import 'dart:ui' as ui;

import 'package:flutter/gestures.dart';
import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../core/geometry/geometry.dart';
import '../core/scene/scene.dart';
import 'cad_painter.dart';

/// Etkileşimli CAD tuvali.
///
/// - Tek parmak sürükleme: kaydırma; iki parmak: yakınlaştırma
/// - Fare tekerleği: imleç etrafında yakınlaştırma
/// - Dokunma: [onTap]
/// - Uzun basıp sürükleme: canlı imleç ([onCursor]), bırakınca [onCursorEnd];
///   bu sırada parmağın üstünde, seçilecek noktayı büyüten bir büyüteç açılır
/// - Fare hareketi: [onCursor]
class CadView extends StatefulWidget {
  final Scene scene;
  final bool dark;
  final bool grid;
  final List<bool> keyVisible;
  final CadViewController controller;
  final EditorOverlay overlay;
  final void Function(Vec2 world, double pixelWorld)? onTap;
  final void Function(Vec2 world, double pixelWorld)? onCursor;
  final void Function(Vec2 world, double pixelWorld)? onCursorEnd;
  final VoidCallback? onViewChanged;

  const CadView({
    super.key,
    required this.scene,
    required this.dark,
    required this.keyVisible,
    required this.controller,
    this.grid = false,
    this.overlay = EditorOverlay.empty,
    this.onTap,
    this.onCursor,
    this.onCursorEnd,
    this.onViewChanged,
  });

  @override
  State<CadView> createState() => _CadViewState();
}

class CadViewController extends ChangeNotifier {
  _CadViewState? _state;
  void zoomExtents() => _state?._zoomExtents();
  void zoomBy(double f) => _state?._zoomCenter(f);
  void invalidateText() => _state?._paragraphs.clear();
  ViewTransform? get view => _state?._view;
  Size get size => _state?._size ?? Size.zero;

  /// Görünür alanın merkezi (dünya)
  Vec2? get center {
    final v = view;
    return v == null ? null : Vec2(v.centerX, v.centerY);
  }
}

class _CadViewState extends State<CadView> {
  ViewTransform? _view;
  Size _size = Size.zero;
  final ParagraphCache _paragraphs = ParagraphCache();
  final Map<FillItem, ui.Path> _paths = {};
  int _token = 0;

  Offset? _lastFocal;
  double _lastScale = 1;
  bool _cursorMode = false;
  int _down = 0; // ekrandaki parmak sayısı
  Offset? _finger; // uzun basışta parmağın ekran konumu (büyüteç için)
  final ParagraphCache _loupeParagraphs = ParagraphCache(800);

  @override
  void initState() {
    super.initState();
    widget.controller._state = this;
  }

  @override
  void didUpdateWidget(covariant CadView old) {
    super.didUpdateWidget(old);
    widget.controller._state = this;
    if (old.scene != widget.scene) {
      _paths.clear();
      _paragraphs.clear();
      _loupeParagraphs.clear();
      // Görünüm korunur (düzenlemelerde zıplama olmasın); ilk sahnede sığdırılır.
      if (_view == null) WidgetsBinding.instance.addPostFrameCallback((_) => _zoomExtents());
    }
    if (old.dark != widget.dark) {
      _paragraphs.clear();
      _loupeParagraphs.clear();
    }
  }

  void _zoomExtents() {
    if (_size.isEmpty || !mounted) return;
    final ext = widget.scene.extents;
    final w = math.max(ext.width, 1e-9), h = math.max(ext.height, 1e-9);
    final s = math.min(_size.width / w, _size.height / h) * 0.88;
    setState(() {
      _view = ViewTransform(ext.center.x, ext.center.y, s.isFinite && s > 0 ? s : 1);
    });
    widget.onViewChanged?.call();
  }

  void _zoomCenter(double f) {
    if (_view == null) return;
    setState(() => _view!.zoomAt(_size.center(Offset.zero), _size, f));
    widget.onViewChanged?.call();
  }

  void _repaint() {
    setState(() => _token++);
    widget.onViewChanged?.call();
  }

  double get _px => 1 / (_view?.scale ?? 1);

  /// Uzun basış imlecini kapatır; [add] ise son konuma nokta eklenir.
  void _finishCursor(Size size, {required bool add}) {
    if (!_cursorMode || !mounted) return;
    _cursorMode = false;
    final f = _finger;
    setState(() => _finger = null);
    if (add && f != null && _view != null) {
      widget.onCursorEnd?.call(_view!.toWorld(f, size), _px);
    }
  }

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(builder: (context, constraints) {
      final size = Size(constraints.maxWidth, constraints.maxHeight);
      if (_size != size) {
        _size = size;
        if (_view == null) WidgetsBinding.instance.addPostFrameCallback((_) => _zoomExtents());
      }
      final view = _view ?? ViewTransform(0, 0, 1);
      final canvasWidget = Listener(
        onPointerSignal: (event) {
          if (event is PointerScrollEvent && _view != null) {
            final f = math.pow(1.0015, -event.scrollDelta.dy).toDouble();
            _view!.zoomAt(event.localPosition, size, f);
            _repaint();
          }
        },
        // Uzun basış bir sebeple sonlanma olayını kaçırırsa (iptal, ikinci
        // parmak vb.) büyüteç takılı kalmasın ve kaydırma kilitlenmesin:
        // parmak kalktıktan sonra hâlâ açıksa kapatılır.
        onPointerDown: (_) => _down++,
        onPointerUp: (_) {
          _down = math.max(0, _down - 1);
          // başka parmak hâlâ ekrandaysa yalnızca kapat, nokta ekleme
          final add = _down == 0;
          scheduleMicrotask(() => _finishCursor(size, add: add));
        },
        onPointerCancel: (_) {
          _down = math.max(0, _down - 1);
          scheduleMicrotask(() => _finishCursor(size, add: false));
        },
        onPointerHover: (e) {
          if (_view != null && e.kind == PointerDeviceKind.mouse && !_cursorMode) {
            widget.onCursor?.call(_view!.toWorld(e.localPosition, size), _px);
          }
        },
        child: GestureDetector(
          behavior: HitTestBehavior.opaque,
          onScaleStart: (d) {
            _lastFocal = d.localFocalPoint;
            _lastScale = 1;
          },
          onScaleUpdate: (d) {
            final v = _view;
            if (v == null || _lastFocal == null || _cursorMode) return;
            final delta = d.localFocalPoint - _lastFocal!;
            v.panBy(delta);
            if (d.pointerCount >= 2 && d.scale > 0) {
              final f = d.scale / _lastScale;
              v.zoomAt(d.localFocalPoint, size, f);
              _lastScale = d.scale;
            }
            _lastFocal = d.localFocalPoint;
            _repaint();
          },
          onScaleEnd: (_) => _lastFocal = null,
          onDoubleTapDown: (d) {
            if (_view == null) return;
            _view!.zoomAt(d.localPosition, size, 2);
            _repaint();
          },
          onDoubleTap: () {},
          onTapUp: (d) {
            if (_view == null) return;
            widget.onTap?.call(_view!.toWorld(d.localPosition, size), _px);
          },
          onLongPressStart: (d) {
            if (_view == null || widget.onCursor == null) return;
            _cursorMode = true;
            HapticFeedback.selectionClick();
            setState(() => _finger = d.localPosition);
            widget.onCursor!(_view!.toWorld(d.localPosition, size), _px);
          },
          onLongPressMoveUpdate: (d) {
            if (_view == null || !_cursorMode) return;
            setState(() => _finger = d.localPosition);
            widget.onCursor?.call(_view!.toWorld(d.localPosition, size), _px);
          },
          onLongPressEnd: (d) {
            if (_view == null || !_cursorMode) return;
            _finger = d.localPosition;
            _finishCursor(size, add: true);
          },
          onLongPressCancel: () => _finishCursor(size, add: false),
          child: RepaintBoundary(
            child: CustomPaint(
              size: size,
              isComplex: true,
              willChange: true,
              painter: _view == null
                  ? null
                  : CadPainter(
                      scene: widget.scene,
                      view: view,
                      keyVisible: widget.keyVisible,
                      dark: widget.dark,
                      paragraphs: _paragraphs,
                      pathCache: _paths,
                      repaintToken: _token,
                      overlay: widget.overlay,
                      grid: widget.grid,
                    ),
            ),
          ),
        ),
      );
      final finger = _finger, target = widget.overlay.cursor;
      if (!_cursorMode || finger == null || target == null || _view == null) return canvasWidget;
      return Stack(children: [
        Positioned.fill(child: canvasWidget),
        _loupe(size, finger, target),
      ]);
    });
  }

  /// Parmağın üstünde açılan büyüteç: seçilecek nokta (yakalama dahil)
  /// ortadaki artı işaretinin tam altındadır.
  Widget _loupe(Size size, Offset finger, Vec2 target) {
    const d = 136.0, gap = 70.0, zoom = 3.0;
    var top = finger.dy - gap - d;
    if (top < 8) top = finger.dy + gap; // üstte yer yoksa parmağın altına
    final left = (finger.dx - d / 2).clamp(8.0, math.max(8.0, size.width - d - 8)).toDouble();
    final v = _view!;
    return Positioned(
      left: left,
      top: top,
      width: d,
      height: d,
      child: IgnorePointer(
        child: DecoratedBox(
          decoration: BoxDecoration(
            shape: BoxShape.circle,
            border: Border.all(color: kAccent, width: 2),
            boxShadow: const [BoxShadow(color: Color(0x99000000), blurRadius: 14, offset: Offset(0, 4))],
          ),
          child: ClipOval(
            child: CustomPaint(
              size: const Size(d, d),
              painter: CadPainter(
                scene: widget.scene,
                view: ViewTransform(target.x, target.y, v.scale * zoom),
                keyVisible: widget.keyVisible,
                dark: widget.dark,
                paragraphs: _loupeParagraphs,
                pathCache: _paths,
                repaintToken: _token,
                overlay: widget.overlay,
                grid: widget.grid,
              ),
              foregroundPainter: _LoupeCross(),
            ),
          ),
        ),
      ),
    );
  }
}

/// Büyütecin ortasındaki hassas artı işareti (ortası boş).
class _LoupeCross extends CustomPainter {
  @override
  void paint(Canvas canvas, Size size) {
    final c = size.center(Offset.zero);
    final shadow = Paint()
      ..color = const Color(0xAA000000)
      ..strokeWidth = 3;
    final p = Paint()
      ..color = kAccent
      ..strokeWidth = 1.4;
    for (final paint in [shadow, p]) {
      canvas.drawLine(c.translate(-22, 0), c.translate(-5, 0), paint);
      canvas.drawLine(c.translate(5, 0), c.translate(22, 0), paint);
      canvas.drawLine(c.translate(0, -22), c.translate(0, -5), paint);
      canvas.drawLine(c.translate(0, 5), c.translate(0, 22), paint);
    }
    canvas.drawCircle(c, 1.6, Paint()..color = kAccent);
  }

  @override
  bool shouldRepaint(covariant _LoupeCross old) => false;
}
