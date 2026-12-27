import 'dart:math' as math;
import 'dart:ui' as ui;

import 'package:flutter/gestures.dart';
import 'package:material_ui/material_ui.dart';

import '../core/geometry/geometry.dart';
import '../core/scene/scene.dart';
import 'cad_painter.dart';

/// Etkileşimli CAD tuvali.
///
/// - Tek parmak sürükleme: kaydırma; iki parmak: yakınlaştırma
/// - Fare tekerleği: imleç etrafında yakınlaştırma
/// - Dokunma: [onTap]
/// - Uzun basıp sürükleme: canlı imleç ([onCursor]), bırakınca [onCursorEnd]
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
      // Görünüm korunur (düzenlemelerde zıplama olmasın); ilk sahnede sığdırılır.
      if (_view == null) WidgetsBinding.instance.addPostFrameCallback((_) => _zoomExtents());
    }
    if (old.dark != widget.dark) _paragraphs.clear();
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

  @override
  Widget build(BuildContext context) {
    return LayoutBuilder(builder: (context, constraints) {
      final size = Size(constraints.maxWidth, constraints.maxHeight);
      if (_size != size) {
        _size = size;
        if (_view == null) WidgetsBinding.instance.addPostFrameCallback((_) => _zoomExtents());
      }
      final view = _view ?? ViewTransform(0, 0, 1);
      return Listener(
        onPointerSignal: (event) {
          if (event is PointerScrollEvent && _view != null) {
            final f = math.pow(1.0015, -event.scrollDelta.dy).toDouble();
            _view!.zoomAt(event.localPosition, size, f);
            _repaint();
          }
        },
        onPointerHover: (e) {
          if (_view != null && e.kind == PointerDeviceKind.mouse) {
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
            widget.onCursor!(_view!.toWorld(d.localPosition, size), _px);
          },
          onLongPressMoveUpdate: (d) {
            if (_view == null || !_cursorMode) return;
            widget.onCursor?.call(_view!.toWorld(d.localPosition, size), _px);
          },
          onLongPressEnd: (d) {
            if (_view == null || !_cursorMode) return;
            _cursorMode = false;
            widget.onCursorEnd?.call(_view!.toWorld(d.localPosition, size), _px);
          },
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
    });
  }
}
