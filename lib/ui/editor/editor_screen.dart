import 'dart:math' as math;
import 'dart:typed_data';

import 'package:file_picker/file_picker.dart';
import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/geometry/geometry.dart';
import '../../core/native/cad_engine.dart';
import '../../core/scene/scene.dart';
import '../../services/pro.dart';
import '../../services/project_store.dart';
import '../../services/settings.dart';
import '../../viewer/cad_painter.dart';
import '../../viewer/cad_view.dart';
import '../pro_sheet.dart';
import '../theme.dart';
import 'layers_sheet.dart';
import 'props_sheet.dart';
import 'viewer3d_screen.dart';
import '../../l10n/i18n.dart';

/// Çizim ve düzenleme araçları.
enum Tool {
  select('Seç', Icons.near_me_outlined), // l10n
  line('Çizgi', Icons.horizontal_rule), // l10n
  polyline('Poliçizgi', Icons.polyline_outlined), // l10n
  circle('Daire', Icons.circle_outlined), // l10n
  arc('Yay', Icons.architecture), // l10n
  rect('Dikdörtgen', Icons.crop_square), // l10n
  text('Metin', Icons.text_fields), // l10n
  dimension('Ölçü', Icons.straighten), // l10n
  measure('Ölç', Icons.square_foot), // l10n
  // seçime uygulanan düzenleme işlemleri
  move('Taşı', Icons.open_with), // l10n
  copy('Kopyala', Icons.copy_all), // l10n
  rotate('Döndür', Icons.rotate_right), // l10n
  scale('Ölçekle', Icons.zoom_out_map), // l10n
  mirror('Aynala', Icons.flip), // l10n
  window('Pencere', Icons.highlight_alt); // l10n

  final String _label;
  final IconData icon;
  const Tool(this._label, this.icon);

  String get label => tr(_label);

  static const drawTools = [select, line, polyline, circle, arc, rect, text, dimension, measure];
  bool get isEdit => index >= Tool.move.index && index <= Tool.mirror.index;
}

class EditorScreen extends StatefulWidget {
  final CadEngine engine;
  final Project project;
  final Tool initialTool;
  const EditorScreen({super.key, required this.engine, required this.project, this.initialTool = Tool.select});

  @override
  State<EditorScreen> createState() => _EditorScreenState();
}

class _EditorScreenState extends State<EditorScreen> {
  late Project _project;
  CadEngine get _en => widget.engine;
  final _view = CadViewController();
  final _settings = AppSettings.instance;
  final _pro = ProService.instance;

  Scene? _scene;
  List<bool> _keyVisible = const [];
  CommandResult? _state;
  int _sceneRevision = -1;
  Float32List? _selSegs;
  double _selOx = 0, _selOy = 0;
  int _layerCount = 0;
  String _unitSymbol = '';
  Map<String, dynamic>? _singleProps;

  Tool _tool = Tool.select;
  final List<Vec2> _pts = [];
  Vec2? _cursor;
  Vec2? _snap;
  String? _snapKind;
  Vec2? _lastPoint;
  bool _multiSelect = false;
  bool _busy = false;
  bool _saving = false;

  @override
  void initState() {
    super.initState();
    _project = widget.project;
    _tool = widget.initialTool;
    _settings.addListener(_onSettings);
    _load();
  }

  @override
  void dispose() {
    _settings.removeListener(_onSettings);
    _en.dispose();
    super.dispose();
  }

  void _onSettings() => setState(() {});

  Future<void> _load() async {
    final info = await _en.run({'op': 'info'});
    final units = (info.data?['units'] as num?)?.toInt() ?? 0;
    _unitSymbol = const {1: 'in', 2: 'ft', 4: 'mm', 5: 'cm', 6: 'm', 7: 'km'}[units] ?? '';
    await _refresh(force: true);
    final warnings = (info.data?['warnings'] as List?) ?? const [];
    if (warnings.isNotEmpty && mounted) {
      showMessage(context, trf('{0} uyarı: {1}', [warnings.length, warnings.first]), error: true);
    }
  }

  /// Motor durumu değiştiyse sahneyi ve seçimi yeniler.
  Future<void> _refresh({bool force = false, CommandResult? r}) async {
    r ??= await _en.run({'op': 'state'});
    final needScene = force || r.revision != _sceneRevision;
    Scene? scene;
    if (needScene) scene = await _en.scene();
    final sel = r.selection.isEmpty ? null : await _en.selectionSegments();
    Map<String, dynamic>? props;
    if (r.selection.length == 1) {
      final p = await _en.run({'op': 'props'});
      if (p.ok) props = p.data as Map<String, dynamic>?;
    }
    if (!mounted) return;
    setState(() {
      _state = r;
      if (scene != null) {
        _scene = scene;
        _sceneRevision = r!.revision;
        _keyVisible = scene.computeKeyVisibility();
        _layerCount = scene.layers.length;
      }
      _singleProps = props;
      _setSelection(sel);
    });
  }

  void _setSelection(Float64List? sel) {
    if (sel == null || sel.isEmpty) {
      _selSegs = null;
      return;
    }
    _selOx = sel[0];
    _selOy = sel[1];
    final f = Float32List(sel.length);
    for (var i = 0; i < sel.length; i += 2) {
      f[i] = sel[i] - _selOx;
      f[i + 1] = sel[i + 1] - _selOy;
    }
    _selSegs = f;
  }

  List<int> get _selection => _state?.selection ?? const [];

  /// Komut çalıştırır; hata varsa gösterir.
  Future<CommandResult?> _cmd(Map<String, dynamic> c, {bool quiet = false}) async {
    setState(() => _busy = true);
    try {
      final r = await _en.run(c);
      if (!r.ok && !quiet && mounted) showMessage(context, r.error ?? tr('İşlem başarısız.'), error: true);
      await _refresh(r: r);
      return r;
    } finally {
      if (mounted) setState(() => _busy = false);
    }
  }

  // ------------------------------------------------------------ araçlar

  bool _requirePro(ProFeature f) {
    if (_pro.has(f)) return true;
    showProSheet(context, feature: f);
    return false;
  }

  void _setTool(Tool t) {
    if ((t == Tool.rotate || t == Tool.scale || t == Tool.mirror) && !_requirePro(ProFeature.advancedEdit)) {
      return;
    }
    if (t.isEdit && _selection.isEmpty) {
      showMessage(context, tr('Önce düzenlenecek nesneleri seçin.'), error: true);
      return;
    }
    setState(() {
      _tool = t;
      _pts.clear();
      _snap = null;
      _cursor = null;
    });
  }

  void _cancel() {
    setState(() {
      _pts.clear();
      _cursor = null;
      _snap = null;
      if (_tool.isEdit || _tool == Tool.window) _tool = Tool.select;
    });
  }

  String get _prompt {
    final n = _pts.length;
    switch (_tool) {
      case Tool.select:
        return _selection.isEmpty
            ? tr('Nesne seçmek için dokunun')
            : trf('{0} nesne seçili', [_selection.length]) + (_multiSelect ? tr(' · çoklu seçim') : '');
      case Tool.window:
        return n == 0 ? tr('Pencerenin ilk köşesi') : tr('Karşı köşe (sola doğru: kesişen seçim)');
      case Tool.line:
        return n == 0 ? tr('Başlangıç noktası') : tr('Sonraki nokta');
      case Tool.polyline:
        return n == 0 ? tr('İlk nokta') : trf('{0} nokta · sonraki nokta', [n]);
      case Tool.circle:
        return n == 0 ? tr('Merkez noktası') : tr('Yarıçap noktası');
      case Tool.arc:
        return [tr('Başlangıç noktası'), tr('Yay üzerindeki ikinci nokta'), tr('Bitiş noktası')][n.clamp(0, 2)];
      case Tool.rect:
        return n == 0 ? tr('İlk köşe') : tr('Karşı köşe');
      case Tool.text:
        return tr('Metin konumu');
      case Tool.dimension:
        return [tr('İlk ölçü noktası'), tr('İkinci ölçü noktası'), tr('Ölçü çizgisi konumu')][n.clamp(0, 2)];
      case Tool.measure:
        if (n == 0) return tr('Noktalara dokunun · hassas seçim için basılı tutun');
        return n < 2 ? tr('Sonraki nokta (basılı tut: büyüteç)') : _measureText();
      case Tool.move:
      case Tool.copy:
        return n == 0 ? tr('Taban noktası') : tr('Hedef nokta');
      case Tool.rotate:
        return n == 0 ? tr('Döndürme merkezi') : tr('Açı yönü (veya değer girin)');
      case Tool.scale:
        return tr('Ölçekleme taban noktası');
      case Tool.mirror:
        return n == 0 ? tr('Ayna çizgisinin ilk noktası') : tr('Ayna çizgisinin ikinci noktası');
    }
  }

  String _measureText() {
    var total = 0.0;
    for (var i = 1; i < _pts.length; i++) {
      total += _pts[i].distanceTo(_pts[i - 1]);
    }
    final last = _pts.last - _pts[_pts.length - 2];
    var deg = last.angle * 180 / math.pi;
    if (deg < 0) deg += 360;
    var s = trf('Uzunluk {0} {1} · Açı {2}°', [fmtNum(total), _unitSymbol, fmtNum(deg, 1)]);
    if (_pts.length >= 3) {
      var a = 0.0;
      for (var i = 0; i < _pts.length; i++) {
        final p = _pts[i], q = _pts[(i + 1) % _pts.length];
        a += p.x * q.y - q.x * p.y;
      }
      s += trf(' · Alan {0}', [fmtNum(a.abs() / 2)]);
    }
    return s;
  }

  double get _snapTolPx => 14;

  Future<Vec2> _snapped(Vec2 p, double px) async {
    if (!_settings.snap || _tool == Tool.select || _tool == Tool.window) {
      _snap = null;
      _snapKind = null;
      return p;
    }
    final r = await _en.run({
      'op': 'snap',
      'p': [p.x, p.y],
      'tol': _snapTolPx * px
    });
    final d = r.data;
    if (r.ok && d is Map) {
      _snap = Vec2((d['x'] as num).toDouble(), (d['y'] as num).toDouble());
      _snapKind = d['kind'] as String?;
      return _snap!;
    }
    _snap = null;
    _snapKind = null;
    return p;
  }

  Future<void> _onCursor(Vec2 p, double px) async {
    final before = _snap;
    final s = await _snapped(p, px);
    // yeni bir noktaya yakalanınca hafif titreşim
    if (_snap != null && (before == null || before.distanceTo(_snap!) > 1e-9)) {
      HapticFeedback.selectionClick();
    }
    if (!mounted) return;
    setState(() => _cursor = s);
  }

  Future<void> _onTap(Vec2 raw, double px) async {
    if (_busy) return;
    if (_tool == Tool.select) {
      await _cmd({
        'op': 'pick',
        'p': [raw.x, raw.y],
        'tol': 12 * px,
        'add': _multiSelect,
      }, quiet: true);
      setState(() => _lastPoint = raw);
      return;
    }
    final p = await _snapped(raw, px);
    setState(() {
      _lastPoint = p;
      _cursor = null;
    });
    await _addPoint(p);
  }

  List<double> _xy(Vec2 v) => [v.x, v.y];

  double _defaultTextHeight() {
    final v = _view.view;
    final h = v == null ? 100.0 : _view.size.height / v.scale;
    final raw = h * 0.025;
    final mag = math.pow(10, (math.log(raw) / math.ln10).floor()).toDouble();
    return (raw / mag).roundToDouble().clamp(1, 9) * mag;
  }

  Future<void> _addPoint(Vec2 p) async {
    _pts.add(p);
    final n = _pts.length;
    switch (_tool) {
      case Tool.select:
        break;
      case Tool.window:
        if (n == 2) {
          final crossing = _pts[1].x < _pts[0].x;
          final a = _pts[0], b = _pts[1];
          _pts.clear();
          final r = await _cmd({'op': 'window', 'a': _xy(a), 'b': _xy(b), 'crossing': crossing, 'add': _multiSelect});
          setState(() => _tool = Tool.select);
          if (r != null && r.ok && mounted) showMessage(context, trf('{0} nesne seçildi', [r.data]));
        }
      case Tool.line:
        if (n == 2) {
          final a = _pts[0], b = _pts[1];
          final r = await _cmd({'op': 'line', 'a': _xy(a), 'b': _xy(b)});
          _pts
            ..clear()
            ..add(r?.ok == true ? b : a);
        }
      case Tool.polyline:
        break;
      case Tool.circle:
        if (n == 2) {
          final c = _pts[0];
          _pts.clear();
          await _cmd({'op': 'circle', 'c': _xy(c), 'r': p.distanceTo(c)});
        }
      case Tool.arc:
        if (n == 3) {
          final a = _pts[0], m = _pts[1], b = _pts[2];
          _pts.clear();
          await _cmd({'op': 'arc3p', 'a': _xy(a), 'm': _xy(m), 'b': _xy(b)});
        }
      case Tool.rect:
        if (n == 2) {
          final a = _pts[0], b = _pts[1];
          _pts.clear();
          await _cmd({'op': 'rect', 'a': _xy(a), 'b': _xy(b)});
        }
      case Tool.text:
        _pts.clear();
        await _textDialog(p);
      case Tool.dimension:
        if (n == 3) {
          final a = _pts[0], b = _pts[1], c = _pts[2];
          _pts.clear();
          await _cmd({'op': 'dimension', 'a': _xy(a), 'b': _xy(b), 'c': _xy(c), 'h': _defaultTextHeight() * 0.8});
        }
      case Tool.measure:
        break;
      case Tool.move:
      case Tool.copy:
        if (n == 2) {
          final d = _pts[1] - _pts[0];
          _pts.clear();
          final op = _tool == Tool.move ? 'move' : 'copy';
          final r = await _cmd({'op': op, 'd': _xy(d)});
          if (r?.ok == true && mounted) {
            showMessage(context, _tool == Tool.move ? tr('Taşındı') : tr('Kopyalandı'));
          }
          setState(() => _tool = Tool.select);
        }
      case Tool.rotate:
        if (n == 2) {
          final base = _pts[0];
          final ang = (_pts[1] - base).angle * 180 / math.pi;
          _pts.clear();
          await _cmd({'op': 'rotate', 'base': _xy(base), 'angle': ang});
          setState(() => _tool = Tool.select);
        }
      case Tool.scale:
        final base = _pts[0];
        _pts.clear();
        final f = await _numberDialog(tr('Ölçek çarpanı'), initial: '2', hint: tr('Örn. 0,5 veya 2'));
        if (f != null) await _cmd({'op': 'scale', 'base': _xy(base), 'factor': f});
        setState(() => _tool = Tool.select);
      case Tool.mirror:
        if (n == 2) {
          final a = _pts[0], b = _pts[1];
          _pts.clear();
          if (!mounted) return;
          final keep = await showDialog<bool>(
            context: context,
            builder: (c) => AlertDialog(
              title: Text(tr('Aynala')),
              content: Text(tr('Orijinal nesneler korunsun mu?')),
              actions: [
                TextButton(onPressed: () => Navigator.pop(c, false), child: Text(tr('Hayır, sil'))),
                FilledButton(onPressed: () => Navigator.pop(c, true), child: Text(tr('Evet, koru'))),
              ],
            ),
          );
          if (keep != null) await _cmd({'op': 'mirror', 'a': _xy(a), 'b': _xy(b), 'keep': keep});
          setState(() => _tool = Tool.select);
        }
    }
    if (mounted) setState(() {});
  }

  Future<void> _finishPolyline({bool close = false}) async {
    if (_pts.length < 2) {
      showMessage(context, tr('En az iki nokta gerekir.'), error: true);
      return;
    }
    final pts = [for (final p in _pts) _xy(p)];
    _pts.clear();
    await _cmd({'op': 'polyline', 'points': pts, 'closed': close});
  }

  Future<double?> _numberDialog(String title, {String initial = '', String? hint, String? suffix}) async {
    final c = TextEditingController(text: initial);
    final r = await showDialog<double>(
      context: context,
      builder: (ctx) {
        void submit() {
          final v = parseNum(c.text);
          if (v == null) return;
          Navigator.pop(ctx, v);
        }

        return AlertDialog(
          title: Text(title),
          content: TextField(
            controller: c,
            autofocus: true,
            keyboardType: const TextInputType.numberWithOptions(decimal: true, signed: true),
            decoration: InputDecoration(hintText: hint, suffixText: suffix),
            onSubmitted: (_) => submit(),
          ),
          actions: [
            TextButton(onPressed: () => Navigator.pop(ctx), child: Text(tr('İptal'))),
            FilledButton(onPressed: submit, child: Text(tr('Tamam'))),
          ],
        );
      },
    );
    return r;
  }

  Future<void> _textDialog(Vec2 p) async {
    final t = TextEditingController();
    final h = TextEditingController(text: fmtPlain(_defaultTextHeight()));
    final ok = await showDialog<bool>(
      context: context,
      builder: (c) => AlertDialog(
        title: Text(tr('Metin ekle')),
        content: Column(mainAxisSize: MainAxisSize.min, children: [
          TextField(
            controller: t,
            autofocus: true,
            minLines: 1,
            maxLines: 4,
            decoration: InputDecoration(hintText: tr('Metin')),
          ),
          const SizedBox(height: 12),
          TextField(
            controller: h,
            keyboardType: const TextInputType.numberWithOptions(decimal: true),
            decoration: InputDecoration(labelText: tr('Yükseklik')),
          ),
        ]),
        actions: [
          TextButton(onPressed: () => Navigator.pop(c, false), child: Text(tr('İptal'))),
          FilledButton(onPressed: () => Navigator.pop(c, true), child: Text(tr('Ekle'))),
        ],
      ),
    );
    if (ok != true) return;
    final height = parseNum(h.text) ?? _defaultTextHeight();
    await _cmd({'op': 'text', 'p': _xy(p), 'h': height, 'text': t.text});
  }

  // ------------------------------------------------------------ dosya

  Future<bool> _save() async {
    if (_saving) return false;
    setState(() => _saving = true);
    try {
      final (data, warnings) = await _en.saveDxf();
      if (warnings.isNotEmpty && mounted) {
        final go = await showDialog<bool>(
          context: context,
          builder: (c) => AlertDialog(
            title: Text(tr('Kaydetme uyarıları')),
            content: SingleChildScrollView(
              child: Text('${tr('Aşağıdaki öğeler DXF dosyasına yazılamıyor ve kaydedilen dosyada yer almayacak:')}'
                  '\n\n• ${warnings.take(12).join('\n• ')}'),
            ),
            actions: [
              TextButton(onPressed: () => Navigator.pop(c, false), child: Text(tr('Vazgeç'))),
              FilledButton(onPressed: () => Navigator.pop(c, true), child: Text(tr('Yine de kaydet'))),
            ],
          ),
        );
        if (go != true) return false;
      }
      final info = await _en.run({'op': 'info'});
      final wasDwg = _project.format == 'dwg';
      _project = await ProjectStore.instance.save(_project, data,
          format: 'dxf',
          entities: (info.data?['entities'] as num?)?.toInt(),
          layers: (info.data?['layers'] as num?)?.toInt());
      await _refresh();
      if (mounted) {
        showMessage(context, wasDwg ? tr('DXF olarak kaydedildi (DWG yazma henüz desteklenmiyor)') : tr('Kaydedildi'));
      }
      return true;
    } on CadException catch (e) {
      if (mounted) showMessage(context, e.message, error: true);
      return false;
    } finally {
      if (mounted) setState(() => _saving = false);
    }
  }

  Future<void> _export() async {
    if (!_requirePro(ProFeature.export)) return;
    try {
      final (data, warnings) = await _en.saveDxf();
      final uri = await FilePicker.saveFile(
        fileName: '${_project.name}.dxf',
        bytes: data,
        mimeType: 'application/dxf',
        dialogTitle: tr('DXF olarak dışa aktar'),
      );
      if (!mounted) return;
      if (uri == null) return;
      showMessage(context,
          warnings.isEmpty ? tr('Dışa aktarıldı') : trf('Dışa aktarıldı · {0} öğe yazılamadı', [warnings.length]));
    } catch (e) {
      if (mounted) showMessage(context, trf('Dışa aktarılamadı: {0}', [e]), error: true);
    }
  }

  Future<bool> _confirmLeave() async {
    if (_state?.dirty != true) return true;
    final r = await showDialog<String>(
      context: context,
      builder: (c) => AlertDialog(
        title: Text(tr('Kaydedilmemiş değişiklikler')),
        content: Text(tr('Çizimde kaydedilmemiş değişiklikler var.')),
        actions: [
          TextButton(onPressed: () => Navigator.pop(c, 'discard'), child: Text(tr('Kaydetme'))),
          TextButton(onPressed: () => Navigator.pop(c), child: Text(tr('İptal'))),
          FilledButton(onPressed: () => Navigator.pop(c, 'save'), child: Text(tr('Kaydet'))),
        ],
      ),
    );
    if (r == 'discard') return true;
    if (r == 'save') return _save();
    return false;
  }

  Future<void> _showInfo() async {
    final r = await _en.run({'op': 'info'});
    if (!mounted || !r.ok) return;
    final d = r.data as Map<String, dynamic>;
    final stats = (d['stats'] as List).cast<List>();
    showModalBottomSheet<void>(
      context: context,
      isScrollControlled: true,
      builder: (c) => DraggableScrollableSheet(
        expand: false,
        initialChildSize: 0.6,
        builder: (c, sc) => ListView(controller: sc, padding: const EdgeInsets.fromLTRB(20, 0, 20, 24), children: [
          Text(tr('Çizim bilgileri'), style: TextStyle(fontSize: 20, fontWeight: FontWeight.w700)),
          const SizedBox(height: 12),
          _infoRow(tr('Dosya'), _project.fileName),
          _infoRow(tr('Kaynak biçim'), '${d['source'] ?? ''} · ${d['version_name']}'),
          _infoRow(tr('Birim'), '${d['units_name']}'),
          _infoRow(tr('Kod sayfası'), '${d['codepage']}'),
          _infoRow(tr('Katman'), '${d['layers']}'),
          _infoRow(tr('Blok'), '${d['blocks']}'),
          _infoRow(tr('Nesne'), '${d['entities']}'),
          const SizedBox(height: 12),
          Text(tr('Nesne türleri'), style: TextStyle(color: CG.textDim, fontWeight: FontWeight.w600)),
          for (final s in stats) _infoRow('${s[0]}', '${s[1]}'),
          if ((d['warnings'] as List).isNotEmpty) ...[
            const SizedBox(height: 12),
            Text(tr('Uyarılar'), style: TextStyle(color: CG.warning, fontWeight: FontWeight.w600)),
            for (final w in d['warnings'] as List)
              Padding(padding: const EdgeInsets.only(top: 6), child: Text('• $w', style: const TextStyle(color: CG.textDim))),
          ],
        ]),
      ),
    );
  }

  Widget _infoRow(String k, String v) => Padding(
        padding: const EdgeInsets.symmetric(vertical: 6),
        child: Row(children: [
          Expanded(child: Text(k, style: const TextStyle(color: CG.textDim))),
          Flexible(child: Text(v, textAlign: TextAlign.right, style: const TextStyle(fontWeight: FontWeight.w600))),
        ]),
      );

  Future<void> _open3d() async {
    if (!_requirePro(ProFeature.view3d)) return;
    Navigator.of(context).push(MaterialPageRoute<void>(
      builder: (_) => Viewer3DScreen(engine: _en, title: _project.name, dark: _settings.darkCanvas),
    ));
  }

  Future<void> _openLayers() async {
    await showLayersSheet(context, engine: _en, onChanged: () => _refresh());
  }

  Future<void> _openProps() async {
    if (_selection.isEmpty) {
      showMessage(context, tr('Özelliklerini görmek için bir nesne seçin.'));
      return;
    }
    await showPropsSheet(context, engine: _en, onChanged: () => _refresh());
  }

  // ------------------------------------------------------------ önizleme

  EditorOverlay _overlay() {
    final c = _cursor;
    final preview = <List<Vec2>>[];
    final pts = _pts;
    if (c != null && pts.isNotEmpty) {
      switch (_tool) {
        case Tool.line:
        case Tool.move:
        case Tool.copy:
        case Tool.rotate:
        case Tool.mirror:
          preview.add([pts.last, c]);
        case Tool.polyline:
        case Tool.measure:
          preview.add([...pts, c]);
        case Tool.circle:
          preview.add(_circlePts(pts[0], c.distanceTo(pts[0])));
          preview.add([pts[0], c]);
        case Tool.arc:
          if (pts.length == 1) {
            preview.add([pts[0], c]);
          } else {
            preview.add(_arcPts(pts[0], pts[1], c));
          }
        case Tool.rect:
        case Tool.window:
          break;
        case Tool.dimension:
          if (pts.length == 1) {
            preview.add([pts[0], c]);
          } else {
            final d = (pts[1] - pts[0]).normalized();
            final n = d.perp;
            final off = (c - pts[0]).dot(n);
            preview.add([pts[0], pts[0] + n * off, pts[1] + n * off, pts[1]]);
          }
        default:
          break;
      }
      if (_tool == Tool.rect) {
        final a = pts[0];
        preview.add([a, Vec2(c.x, a.y), c, Vec2(a.x, c.y), a]);
      }
    } else if (pts.length >= 2 && (_tool == Tool.polyline || _tool == Tool.measure)) {
      preview.add(List.of(pts));
    }
    // taşıma/kopyalama sırasında seçimi kaydırılmış göster
    double ox = _selOx, oy = _selOy;
    if ((_tool == Tool.move || _tool == Tool.copy) && c != null && pts.isNotEmpty) {
      ox += c.x - pts[0].x;
      oy += c.y - pts[0].y;
    }
    return EditorOverlay(
      selection: _selSegs,
      selOx: ox,
      selOy: oy,
      preview: preview,
      marks: List.of(pts),
      snap: _snap,
      cursor: _tool == Tool.select ? null : c,
      window: _tool == Tool.window && pts.isNotEmpty && c != null ? (pts[0], c) : null,
      crossing: _tool == Tool.window && pts.isNotEmpty && c != null && c.x < pts[0].x,
    );
  }

  List<Vec2> _circlePts(Vec2 c, double r) =>
      [for (var i = 0; i <= 72; i++) c + Vec2.polar(i * math.pi * 2 / 72, r)];

  List<Vec2> _arcPts(Vec2 a, Vec2 m, Vec2 b) {
    final d = 2 * (a.x * (m.y - b.y) + m.x * (b.y - a.y) + b.x * (a.y - m.y));
    if (d.abs() < 1e-12) return [a, m, b];
    final a2 = a.x * a.x + a.y * a.y, m2 = m.x * m.x + m.y * m.y, b2 = b.x * b.x + b.y * b.y;
    final c = Vec2((a2 * (m.y - b.y) + m2 * (b.y - a.y) + b2 * (a.y - m.y)) / d,
        (a2 * (b.x - m.x) + m2 * (a.x - b.x) + b2 * (m.x - a.x)) / d);
    final r = a.distanceTo(c);
    double norm(double x) => (x % (2 * math.pi) + 2 * math.pi) % (2 * math.pi);
    final sa = (a - c).angle, ma = (m - c).angle, ea = (b - c).angle;
    var sweep = norm(ea - sa);
    if (norm(ma - sa) > sweep) sweep = sweep - 2 * math.pi;
    return [for (var i = 0; i <= 48; i++) c + Vec2.polar(sa + sweep * i / 48, r)];
  }

  // ------------------------------------------------------------ arayüz

  @override
  Widget build(BuildContext context) {
    final st = _state;
    return PopScope(
      canPop: false,
      onPopInvokedWithResult: (didPop, _) async {
        if (didPop) return;
        if (await _confirmLeave() && context.mounted) Navigator.of(context).pop();
      },
      child: Scaffold(
        appBar: AppBar(
          titleSpacing: 0,
          title: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
            Text(_project.name, overflow: TextOverflow.ellipsis, style: const TextStyle(fontSize: 17)),
            Text(st?.dirty == true ? tr('Kaydedilmedi') : trf('{0} · kayıtlı', [_project.format.toUpperCase()]),
                style: TextStyle(fontSize: 12, color: st?.dirty == true ? CG.warning : CG.textDim)),
          ]),
          actions: [
            IconButton(
              tooltip: st?.undoLabel == null ? tr('Geri al') : trf('Geri al: {0}', [st!.undoLabel]),
              onPressed: st?.canUndo == true ? () => _cmd({'op': 'undo'}) : null,
              icon: const Icon(Icons.undo),
            ),
            IconButton(
              tooltip: st?.redoLabel == null ? tr('Yinele') : trf('Yinele: {0}', [st!.redoLabel]),
              onPressed: st?.canRedo == true ? () => _cmd({'op': 'redo'}) : null,
              icon: const Icon(Icons.redo),
            ),
            IconButton(
              tooltip: tr('Kaydet'),
              onPressed: _saving ? null : _save,
              icon: _saving
                  ? const SizedBox(width: 20, height: 20, child: CircularProgressIndicator(strokeWidth: 2))
                  : Icon(Icons.save_outlined, color: st?.dirty == true ? CG.cyan : null),
            ),
            PopupMenuButton<String>(
              icon: const Icon(Icons.more_vert),
              color: CG.cardHi,
              onSelected: (v) {
                switch (v) {
                  case '3d':
                    _open3d();
                  case 'export':
                    _export();
                  case 'info':
                    _showInfo();
                  case 'all':
                    _cmd({'op': 'select_all'});
                  case 'bg':
                    _settings.setDarkCanvas(!_settings.darkCanvas);
                }
              },
              itemBuilder: (_) => [
                _menu('3d', Icons.view_in_ar_outlined, tr('3B görünüm'), pro: !_pro.has(ProFeature.view3d)),
                _menu('export', Icons.ios_share, tr('DXF olarak dışa aktar'), pro: !_pro.has(ProFeature.export)),
                _menu('all', Icons.select_all, tr('Tümünü seç')),
                _menu('bg', Icons.contrast, _settings.darkCanvas ? tr('Açık zemin') : tr('Koyu zemin')),
                _menu('info', Icons.info_outline, tr('Çizim bilgileri')),
              ],
            ),
          ],
        ),
        body: Column(children: [
          Expanded(child: _canvas()),
          if (_selection.isNotEmpty && !_tool.isEdit) _editBar(),
          _toolRow(),
          _infoRows(),
        ]),
      ),
    );
  }

  PopupMenuItem<String> _menu(String v, IconData i, String t, {bool pro = false}) => PopupMenuItem(
        value: v,
        child: Row(children: [
          Icon(i, size: 20, color: CG.textDim),
          const SizedBox(width: 12),
          Text(t),
          if (pro) ...[const SizedBox(width: 8), const ProBadge()],
        ]),
      );

  Widget _canvas() {
    final scene = _scene;
    if (scene == null) {
      return const Center(child: CircularProgressIndicator());
    }
    final coord = _cursor ?? _lastPoint;
    return Stack(children: [
      Positioned.fill(
        child: CadView(
          scene: scene,
          dark: _settings.darkCanvas,
          grid: _settings.grid,
          keyVisible: _keyVisible,
          controller: _view,
          overlay: _overlay(),
          onTap: _onTap,
          onCursor: _tool == Tool.select ? null : _onCursor,
          onCursorEnd: (p, px) async {
            if (_tool == Tool.select) return;
            final s = _cursor ?? p;
            setState(() {
              _cursor = null;
              _lastPoint = s;
            });
            await _addPoint(s);
          },
        ),
      ),
      // koordinat göstergesi
      Positioned(
        left: 12,
        top: 12,
        child: _glass(Row(mainAxisSize: MainAxisSize.min, children: [
          Text('X  ', style: TextStyle(color: CG.cyan.withValues(alpha: 0.9), fontWeight: FontWeight.w700)),
          Text(coord == null ? '—' : fmtNum(coord.x), style: const TextStyle(fontFeatures: [FontFeature.tabularFigures()])),
          const SizedBox(width: 14),
          Text('Y  ', style: TextStyle(color: CG.cyan.withValues(alpha: 0.9), fontWeight: FontWeight.w700)),
          Text(coord == null ? '—' : fmtNum(coord.y), style: const TextStyle(fontFeatures: [FontFeature.tabularFigures()])),
          if (_unitSymbol.isNotEmpty) Text(trf('  {0}', [_unitSymbol]), style: const TextStyle(color: CG.textDim)),
        ])),
      ),
      if (_snapKind != null && _snap != null)
        Positioned(
          left: 12,
          top: 56,
          child: _glass(Text(_snapKind!, style: const TextStyle(color: CG.warning, fontSize: 12))),
        ),
      // sağ butonlar
      Positioned(
        right: 12,
        top: 12,
        child: Column(children: [
          _roundBtn(Icons.my_location, tr('Nesne yakalama'), () => _settings.setSnap(!_settings.snap),
              active: _settings.snap),
          const SizedBox(height: 10),
          _roundBtn(Icons.grid_4x4, tr('Izgara'), () => _settings.setGrid(!_settings.grid), active: _settings.grid),
          const SizedBox(height: 10),
          _roundBtn(Icons.fit_screen_outlined, tr('Sığdır'), _view.zoomExtents),
          const SizedBox(height: 10),
          _roundBtn(Icons.add, tr('Yakınlaştır'), () => _view.zoomBy(1.5)),
          const SizedBox(height: 10),
          _roundBtn(Icons.remove, tr('Uzaklaştır'), () => _view.zoomBy(1 / 1.5)),
        ]),
      ),
      // komut satırı
      Positioned(left: 12, right: 70, bottom: 12, child: _promptBar()),
      if (_busy)
        const Positioned(
            top: 0, left: 0, right: 0, child: LinearProgressIndicator(minHeight: 2, color: CG.cyan)),
    ]);
  }

  Widget _glass(Widget child) => Container(
        padding: const EdgeInsets.symmetric(horizontal: 12, vertical: 8),
        decoration: BoxDecoration(
          color: CG.surface.withValues(alpha: 0.88),
          borderRadius: BorderRadius.circular(10),
          border: Border.all(color: CG.border),
        ),
        child: DefaultTextStyle.merge(style: const TextStyle(fontSize: 13, color: CG.text), child: child),
      );

  Widget _roundBtn(IconData icon, String tip, VoidCallback onTap, {bool active = false}) => Tooltip(
        message: tip,
        child: Material(
          color: active ? CG.cyan.withValues(alpha: 0.18) : CG.surface.withValues(alpha: 0.9),
          shape: CircleBorder(side: BorderSide(color: active ? CG.cyan : CG.border)),
          child: InkWell(
            customBorder: const CircleBorder(),
            onTap: onTap,
            child: SizedBox(width: 44, height: 44, child: Icon(icon, size: 21, color: active ? CG.cyan : CG.text)),
          ),
        ),
      );

  Widget _promptBar() {
    final actions = <Widget>[];
    void add(String label, VoidCallback f, {bool primary = false}) {
      actions.add(Padding(
        padding: const EdgeInsets.only(left: 6),
        child: primary
            ? FilledButton(
                style: FilledButton.styleFrom(minimumSize: const Size(0, 34), padding: const EdgeInsets.symmetric(horizontal: 12)),
                onPressed: f,
                child: Text(label, style: const TextStyle(fontSize: 13)))
            : OutlinedButton(
                style: OutlinedButton.styleFrom(minimumSize: const Size(0, 34), padding: const EdgeInsets.symmetric(horizontal: 12)),
                onPressed: f,
                child: Text(label, style: const TextStyle(fontSize: 13))),
      ));
    }

    if (_tool == Tool.select) {
      add(_multiSelect ? tr('Çoklu: açık') : tr('Çoklu'), () => setState(() => _multiSelect = !_multiSelect));
      add(tr('Pencere'), () => _setTool(Tool.window));
    } else {
      if (_tool == Tool.polyline && _pts.length >= 2) {
        add(tr('Bitir'), () => _finishPolyline(), primary: true);
        if (_pts.length >= 3) add(tr('Kapat'), () => _finishPolyline(close: true));
      }
      if ((_tool == Tool.polyline || _tool == Tool.measure) && _pts.isNotEmpty) {
        add(tr('Geri'), () => setState(() => _pts.removeLast()));
      }
      if (_tool == Tool.circle && _pts.length == 1) {
        add(tr('Yarıçap gir'), () async {
          final r = await _numberDialog(tr('Yarıçap'), suffix: _unitSymbol);
          if (r != null && _pts.isNotEmpty) {
            final c = _pts[0];
            _pts.clear();
            await _cmd({'op': 'circle', 'c': _xy(c), 'r': r});
          }
        });
      }
      if (_tool == Tool.line && _pts.length == 1) {
        add(tr('Uzunluk/açı'), () async {
          final l = await _numberDialog(tr('Uzunluk'), suffix: _unitSymbol);
          if (l == null || !mounted) return;
          final a = await _numberDialog(tr('Açı'), initial: '0', suffix: '°');
          if (a == null || _pts.isEmpty) return;
          await _addPoint(_pts[0] + Vec2.polar(a * math.pi / 180, l));
        });
      }
      if ((_tool == Tool.move || _tool == Tool.copy) && _pts.length == 1) {
        add(tr('ΔX/ΔY gir'), () async {
          final dx = await _numberDialog('ΔX', initial: '0', suffix: _unitSymbol);
          if (dx == null || !mounted) return;
          final dy = await _numberDialog('ΔY', initial: '0', suffix: _unitSymbol);
          if (dy == null || _pts.isEmpty) return;
          await _addPoint(_pts[0] + Vec2(dx, dy));
        });
      }
      if (_tool == Tool.rotate && _pts.length == 1) {
        add(tr('Açı gir'), () async {
          final a = await _numberDialog(tr('Döndürme açısı (saat yönü tersine)'), initial: '90', suffix: '°');
          if (a == null || _pts.isEmpty) return;
          final base = _pts[0];
          _pts.clear();
          await _cmd({'op': 'rotate', 'base': _xy(base), 'angle': a});
          setState(() => _tool = Tool.select);
        });
      }
      add(_tool == Tool.measure && _pts.isNotEmpty ? tr('Temizle') : tr('İptal'), _cancel);
    }
    return _glass(Row(children: [
      Icon(_tool.icon, size: 18, color: CG.cyan),
      const SizedBox(width: 8),
      Expanded(child: Text(_prompt, maxLines: 2, overflow: TextOverflow.ellipsis)),
      ...actions,
    ]));
  }

  Widget _editBar() {
    Widget b(IconData i, String l, VoidCallback f, {bool pro = false, Color? color}) => InkWell(
          onTap: f,
          borderRadius: BorderRadius.circular(10),
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 6),
            child: Column(mainAxisSize: MainAxisSize.min, children: [
              Stack(clipBehavior: Clip.none, children: [
                Icon(i, size: 22, color: color ?? CG.text),
                if (pro)
                  const Positioned(right: -10, top: -6, child: Icon(Icons.workspace_premium, size: 13, color: CG.cyan)),
              ]),
              const SizedBox(height: 3),
              Text(l, style: TextStyle(fontSize: 11, color: color ?? CG.textDim)),
            ]),
          ),
        );
    final adv = !_pro.has(ProFeature.advancedEdit);
    return Container(
      decoration: const BoxDecoration(
        color: CG.cardHi,
        border: Border(top: BorderSide(color: CG.border)),
      ),
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        padding: const EdgeInsets.symmetric(horizontal: 6),
        child: Row(children: [
          b(Icons.open_with, tr('Taşı'), () => _setTool(Tool.move)),
          b(Icons.copy_all, tr('Kopyala'), () => _setTool(Tool.copy)),
          b(Icons.rotate_right, tr('Döndür'), () => _setTool(Tool.rotate), pro: adv),
          b(Icons.zoom_out_map, tr('Ölçekle'), () => _setTool(Tool.scale), pro: adv),
          b(Icons.flip, tr('Aynala'), () => _setTool(Tool.mirror), pro: adv),
          b(Icons.tune, tr('Özellikler'), _openProps),
          b(Icons.delete_outline, tr('Sil'), () => _cmd({'op': 'delete'}), color: CG.danger),
          b(Icons.close, tr('Bırak'), () => _cmd({'op': 'clear_selection'})),
        ]),
      ),
    );
  }

  Widget _toolRow() {
    return Container(
      color: CG.surface,
      padding: const EdgeInsets.symmetric(vertical: 8),
      child: SingleChildScrollView(
        scrollDirection: Axis.horizontal,
        padding: const EdgeInsets.symmetric(horizontal: 8),
        child: Row(children: [
          for (final t in Tool.drawTools)
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 3),
              child: _toolBtn(t),
            ),
        ]),
      ),
    );
  }

  Widget _toolBtn(Tool t) {
    final active = _tool == t || (t == Tool.select && (_tool.isEdit || _tool == Tool.window));
    return Material(
      color: active ? CG.cyan.withValues(alpha: 0.16) : Colors.transparent,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.circular(12),
        side: BorderSide(color: active ? CG.cyan : Colors.transparent),
      ),
      child: InkWell(
        borderRadius: BorderRadius.circular(12),
        onTap: () => _setTool(t),
        child: SizedBox(
          width: 64,
          height: 58,
          child: Column(mainAxisAlignment: MainAxisAlignment.center, children: [
            Stack(clipBehavior: Clip.none, children: [
              Icon(t.icon, color: active ? CG.cyan : CG.text, size: 23),
            ]),
            const SizedBox(height: 4),
            Padding(
              padding: const EdgeInsets.symmetric(horizontal: 2),
              child: FittedBox(
                fit: BoxFit.scaleDown,
                child: Text(t.label,
                    style: TextStyle(fontSize: 11, color: active ? CG.cyan : CG.textDim, fontWeight: FontWeight.w600)),
              ),
            ),
          ]),
        ),
      ),
    );
  }

  Widget _infoRows() {
    final props = _singleProps;
    final cur = _state?.currentLayer ?? '0';
    final propText = props != null
        ? trf('{0} · Katman: {1}', [props['name'], props['layer']])
        : _selection.length > 1
            ? trf('{0} nesne seçili', [_selection.length])
            : trf('Katman: {0} · Çizgi: Devamlı', [cur]);
    return Container(
      color: CG.surface,
      child: SafeArea(
        top: false,
        child: Column(children: [
          const Divider(),
          _rowTile(Icons.layers_outlined, tr('Katmanlar'), trf('{0} katman', [_layerCount]), _openLayers),
          const Divider(indent: 56),
          _rowTile(Icons.tune, tr('Özellikler'), propText, _openProps),
        ]),
      ),
    );
  }

  Widget _rowTile(IconData i, String title, String value, VoidCallback onTap) => InkWell(
        onTap: onTap,
        child: Padding(
          padding: const EdgeInsets.symmetric(horizontal: 16, vertical: 11),
          child: Row(children: [
            Icon(i, color: CG.cyan, size: 22),
            const SizedBox(width: 18),
            Text(title, style: const TextStyle(fontWeight: FontWeight.w600, fontSize: 15)),
            const SizedBox(width: 12),
            Expanded(
                child: Text(value,
                    textAlign: TextAlign.right,
                    overflow: TextOverflow.ellipsis,
                    style: const TextStyle(color: CG.textDim, fontSize: 13))),
            const SizedBox(width: 6),
            const Icon(Icons.chevron_right, color: CG.textDim, size: 20),
          ]),
        ),
      );
}
