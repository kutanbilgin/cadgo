import 'dart:convert';
import 'dart:math' as math;
import 'dart:typed_data';

import '../../geometry/curves.dart';
import '../../geometry/geometry.dart';
import '../../model/document.dart';
import '../../model/entities.dart';
import '../text_decoding.dart';

class DxfFormatException implements Exception {
  final String message;
  DxfFormatException(this.message);
  @override
  String toString() => message;
}

/// Grup kodu / değer çifti listesi (tek bir nesnenin etiketleri).
class _Tags {
  final List<int> codes = [];
  final List<String> values = [];

  int get length => codes.length;

  String? str(int code) {
    for (var i = 0; i < codes.length; i++) {
      if (codes[i] == code) return values[i];
    }
    return null;
  }

  double dbl(int code, [double def = 0]) {
    final s = str(code);
    if (s == null) return def;
    return double.tryParse(s.trim()) ?? def;
  }

  int integer(int code, [int def = 0]) {
    final s = str(code);
    if (s == null) return def;
    final t = s.trim();
    return int.tryParse(t) ?? double.tryParse(t)?.toInt() ?? def;
  }

  bool has(int code) => codes.contains(code);

  Vec2 point(int xCode, [Vec2 def = Vec2.zero]) {
    if (!has(xCode)) return def;
    return Vec2(dbl(xCode), dbl(xCode + 10));
  }

  Vec3 vec3(int xCode, Vec3 def) {
    if (!has(xCode)) return def;
    return Vec3(dbl(xCode), dbl(xCode + 10), dbl(xCode + 20, def.z));
  }

  double dblAt(int i) => double.tryParse(values[i].trim()) ?? 0;
  int intAt(int i) {
    final t = values[i].trim();
    return int.tryParse(t) ?? double.tryParse(t)?.toInt() ?? 0;
  }
}

/// ASCII DXF okuyucu. Bayt dizisinden [CadDocument] üretir.
class DxfReader {
  late final List<String> _lines;
  int _pos = 0; // satır indeksi (her çift 2 satır)
  final CadDocument doc = CadDocument();

  /// Mevcut grup
  int _code = 0;
  String _value = '';

  static CadDocument read(Uint8List bytes) {
    final r = DxfReader._();
    r._load(bytes);
    r._parse();
    return r.doc;
  }

  DxfReader._();

  void _load(Uint8List bytes) {
    if (bytes.length > 22) {
      final head = latin1.decode(bytes.sublist(0, 18));
      if (head == 'AutoCAD Binary DXF') {
        throw DxfFormatException(
            'İkili (binary) DXF henüz desteklenmiyor. Dosyayı ASCII DXF olarak kaydedin.');
      }
    }
    // Kod sayfasını bulmak için başlıktan hızlı bir latin1 okuma yap.
    final probeLen = math.min(bytes.length, 64 * 1024);
    final probe = latin1.decode(bytes.sublist(0, probeLen));
    var codepage = 'ANSI_1252';
    final m = RegExp(r'\$DWGCODEPAGE\s*\r?\n\s*3\s*\r?\n([^\r\n]*)').firstMatch(probe);
    if (m != null) codepage = m.group(1)!.trim();
    doc.codepage = codepage;
    final text = decodeSmart(bytes, codepage);
    _lines = const LineSplitter().convert(text);
  }

  bool _next() {
    if (_pos + 1 >= _lines.length) return false;
    _code = int.tryParse(_lines[_pos].trim()) ?? -1;
    _value = _lines[_pos + 1];
    _pos += 2;
    if (_code == -1) {
      // Bozuk satır: bir satır kayarak yeniden senkronize ol
      _pos -= 1;
      return _next();
    }
    return true;
  }

  void _pushBack() => _pos -= 2;

  void _parse() {
    while (_next()) {
      if (_code == 0 && _value.trim() == 'SECTION') {
        if (!_next()) break;
        final name = _value.trim();
        switch (name) {
          case 'HEADER':
            _parseHeader();
            break;
          case 'TABLES':
            _parseTables();
            break;
          case 'BLOCKS':
            _parseBlocks();
            break;
          case 'ENTITIES':
            _parseEntitiesSection();
            break;
          default:
            _skipSection();
        }
      } else if (_code == 0 && _value.trim() == 'EOF') {
        break;
      }
    }
    // Varsayılan katman garanti olsun
    doc.layer('0');
  }

  void _skipSection() {
    while (_next()) {
      if (_code == 0 && _value.trim() == 'ENDSEC') return;
    }
  }

  // ---------------------------------------------------------------- HEADER
  void _parseHeader() {
    String? varName;
    final vals = <int, String>{};
    void flush() {
      if (varName == null) return;
      double d(int c) => double.tryParse(vals[c]?.trim() ?? '') ?? 0;
      switch (varName) {
        case r'$ACADVER':
          doc.version = vals[1]?.trim() ?? '';
          break;
        case r'$INSUNITS':
          doc.insUnits = d(70).toInt();
          break;
        case r'$LTSCALE':
          final v = d(40);
          if (v > 0) doc.ltScale = v;
          break;
        case r'$EXTMIN':
          doc.extMin = Vec2(d(10), d(20));
          break;
        case r'$EXTMAX':
          doc.extMax = Vec2(d(10), d(20));
          break;
        case r'$INSBASE':
          doc.insBase = Vec2(d(10), d(20));
          break;
      }
      vals.clear();
    }

    while (_next()) {
      if (_code == 0) {
        flush();
        if (_value.trim() == 'ENDSEC') return;
      } else if (_code == 9) {
        flush();
        varName = _value.trim();
      } else {
        vals[_code] = _value;
      }
    }
  }

  // ---------------------------------------------------------------- TABLES
  void _parseTables() {
    while (_next()) {
      if (_code != 0) continue;
      final v = _value.trim();
      if (v == 'ENDSEC') return;
      if (v == 'TABLE') continue;
      if (v == 'ENDTAB') continue;
      final tags = _readTags();
      switch (v) {
        case 'LAYER':
          _addLayer(tags);
          break;
        case 'LTYPE':
          _addLinetype(tags);
          break;
        case 'STYLE':
          _addStyle(tags);
          break;
      }
    }
  }

  /// Bir sonraki 0 koduna kadar etiketleri okur.
  _Tags _readTags() {
    final t = _Tags();
    while (_next()) {
      if (_code == 0) {
        _pushBack();
        break;
      }
      t.codes.add(_code);
      t.values.add(_value);
    }
    return t;
  }

  void _addLayer(_Tags t) {
    final name = t.str(2)?.trim();
    if (name == null || name.isEmpty) return;
    final l = Layer(name);
    final flags = t.integer(70);
    l.frozen = (flags & 1) != 0;
    l.locked = (flags & 4) != 0;
    final c = t.integer(62, 7);
    l.on = c >= 0;
    l.aci = c.abs() == 0 ? 7 : c.abs();
    if (t.has(420)) l.trueColor = t.integer(420);
    l.linetype = t.str(6)?.trim() ?? 'CONTINUOUS';
    l.lineweight = t.integer(370, -3);
    if (t.has(290)) l.plot = t.integer(290) != 0;
    doc.addLayer(l);
  }

  void _addLinetype(_Tags t) {
    final name = t.str(2)?.trim();
    if (name == null || name.isEmpty) return;
    final lt = Linetype(name);
    lt.description = t.str(3) ?? '';
    for (var i = 0; i < t.length; i++) {
      if (t.codes[i] == 49) lt.pattern.add(t.dblAt(i));
    }
    doc.addLinetype(lt);
  }

  void _addStyle(_Tags t) {
    final name = t.str(2)?.trim();
    if (name == null) return;
    final s = CadTextStyle(name);
    s.font = t.str(3)?.trim() ?? '';
    s.bigFont = t.str(4)?.trim() ?? '';
    s.height = t.dbl(40);
    s.widthFactor = t.dbl(41, 1);
    if (s.widthFactor <= 0) s.widthFactor = 1;
    s.oblique = degToRad(t.dbl(50));
    doc.addTextStyle(s);
  }

  // ---------------------------------------------------------------- BLOCKS
  void _parseBlocks() {
    while (_next()) {
      if (_code != 0) continue;
      final v = _value.trim();
      if (v == 'ENDSEC') return;
      if (v == 'BLOCK') {
        final t = _readTags();
        final name = t.str(2)?.trim() ?? '';
        final b = Block(name);
        b.flags = t.integer(70);
        b.basePoint = t.point(10);
        _readEntityList(b.entities, null, 'ENDBLK');
        if (name.isNotEmpty) doc.addBlock(b);
      }
    }
  }

  // -------------------------------------------------------------- ENTITIES
  void _parseEntitiesSection() {
    _readEntityList(doc.entities, doc.paperEntities, 'ENDSEC');
  }

  /// [terminator] görülene kadar nesneleri okur.
  void _readEntityList(List<Entity> target, List<Entity>? paper, String terminator) {
    while (_next()) {
      if (_code != 0) continue;
      final type = _value.trim();
      if (type == terminator) {
        if (terminator == 'ENDBLK') _readTags(); // ENDBLK etiketlerini atla
        return;
      }
      if (type == 'ENDSEC' || type == 'EOF') {
        _pushBack();
        return;
      }
      final e = _readEntity(type);
      if (e == null) continue;
      if (paper != null && e.paperSpace) {
        paper.add(e);
      } else {
        target.add(e);
      }
    }
  }

  Entity? _readEntity(String type) {
    final t = _readTags();
    Entity? e;
    try {
      switch (type) {
        case 'LINE':
          e = LineEntity()
            ..start = t.point(10)
            ..end = t.point(11);
          break;
        case 'POINT':
          e = PointEntity()..position = t.point(10);
          break;
        case 'CIRCLE':
          e = CircleEntity()
            ..center = t.point(10)
            ..radius = t.dbl(40);
          break;
        case 'ARC':
          e = ArcEntity()
            ..center = t.point(10)
            ..radius = t.dbl(40)
            ..startAngle = degToRad(t.dbl(50))
            ..endAngle = degToRad(t.dbl(51));
          break;
        case 'ELLIPSE':
          e = EllipseEntity()
            ..center = t.point(10)
            ..majorAxis = t.point(11, const Vec2(1, 0))
            ..ratio = t.dbl(40, 1)
            ..startParam = t.dbl(41, 0)
            ..endParam = t.dbl(42, twoPi);
          break;
        case 'LWPOLYLINE':
          e = _lwpolyline(t);
          break;
        case 'POLYLINE':
          e = _polyline(t);
          break;
        case 'SPLINE':
          e = _spline(t);
          break;
        case 'SOLID':
        case 'TRACE':
          e = SolidEntity()
            ..filled = true
            ..corners = [t.point(10), t.point(11), t.point(12), t.point(13, t.point(12))];
          break;
        case '3DFACE':
          e = SolidEntity()
            ..filled = false
            ..invisibleEdges = t.integer(70)
            ..corners = [t.point(10), t.point(11), t.point(12), t.point(13, t.point(12))];
          break;
        case 'TEXT':
          e = _text(t, false);
          break;
        case 'ATTDEF':
          // Blok tanımındaki öznitelik şablonu: çizilmez.
          e = null;
          break;
        case 'MTEXT':
          e = _mtext(t);
          break;
        case 'INSERT':
          e = _insert(t);
          break;
        case 'DIMENSION':
          e = _dimension(t);
          break;
        case 'LEADER':
          e = _leader(t);
          break;
        case 'XLINE':
        case 'RAY':
          e = XLineEntity()
            ..ray = type == 'RAY'
            ..base = t.point(10)
            ..direction = t.point(11, const Vec2(1, 0));
          break;
        case 'HATCH':
          e = _hatch(t);
          break;
        case 'IMAGE':
        case 'WIPEOUT':
          e = _image(t, type == 'WIPEOUT');
          break;
        case 'SEQEND':
        case 'VERTEX':
        case 'ATTRIB':
          e = null; // yetim dizi elemanları
          break;
        default:
          e = UnsupportedEntity(type);
      }
    } catch (err) {
      doc.warnings.add('$type okunamadı: $err');
      return null;
    }
    if (e != null) _common(e, t);
    return e;
  }

  void _common(Entity e, _Tags t) {
    final layer = t.str(8)?.trim();
    if (layer != null && layer.isNotEmpty) e.layer = layer;
    if (t.has(62)) e.aci = t.integer(62);
    if (t.has(420)) e.trueColor = t.integer(420);
    final lt = t.str(6)?.trim();
    if (lt != null && lt.isNotEmpty) e.linetype = lt;
    e.linetypeScale = t.dbl(48, 1);
    if (e.linetypeScale <= 0) e.linetypeScale = 1;
    if (t.has(370)) e.lineweight = t.integer(370);
    e.invisible = t.integer(60) != 0;
    e.paperSpace = t.integer(67) != 0;
    e.handle = t.str(5)?.trim() ?? '';
    if (t.has(210)) {
      e.extrusion = t.vec3(210, Vec3.zAxis);
    }
    doc.layer(e.layer); // katman tabloda yoksa oluştur
  }

  PolylineEntity _lwpolyline(_Tags t) {
    final e = PolylineEntity();
    final flags = t.integer(70);
    e.closed = (flags & 1) != 0;
    e.constantWidth = t.dbl(43);
    e.elevation = t.dbl(38);
    double? x;
    double y = 0, bulge = 0, sw = 0, ew = 0;
    void flush() {
      if (x != null) e.vertices.add(PolyVertex(Vec2(x!, y), bulge, sw, ew));
      x = null;
      y = 0;
      bulge = 0;
      sw = 0;
      ew = 0;
    }

    for (var i = 0; i < t.length; i++) {
      switch (t.codes[i]) {
        case 10:
          flush();
          x = t.dblAt(i);
          break;
        case 20:
          y = t.dblAt(i);
          break;
        case 40:
          sw = t.dblAt(i);
          break;
        case 41:
          ew = t.dblAt(i);
          break;
        case 42:
          bulge = t.dblAt(i);
          break;
      }
    }
    flush();
    return e;
  }

  PolylineEntity _polyline(_Tags t) {
    final e = PolylineEntity();
    final flags = t.integer(70);
    e.closed = (flags & 1) != 0;
    e.is3d = (flags & 8) != 0;
    final isMesh = (flags & 16) != 0;
    final isPolyface = (flags & 64) != 0;
    e.elevation = t.dbl(30);
    e.constantWidth = t.dbl(40);
    final splineFit = (flags & 4) != 0;
    if (isMesh) {
      e.meshM = t.integer(71);
      e.meshN = t.integer(72);
      e.meshClosedM = (flags & 1) != 0;
      e.meshClosedN = (flags & 32) != 0;
      e.is3d = true;
    }
    if (isPolyface) e.is3d = true;
    // Ardından gelen VERTEX nesneleri
    while (_next()) {
      if (_code != 0) continue;
      final type = _value.trim();
      if (type == 'VERTEX') {
        final vt = _readTags();
        final vf = vt.integer(70);
        if (isPolyface && (vf & 128) != 0 && (vf & 64) == 0) {
          final idx = <int>[];
          for (final c in [71, 72, 73, 74]) {
            final v = vt.integer(c);
            if (v != 0) idx.add(v);
          }
          e.faces.add(idx);
          continue;
        }
        if (splineFit && (vf & 16) != 0) continue; // çerçeve kontrol noktası
        e.vertices.add(PolyVertex(vt.point(10), vt.dbl(42), vt.dbl(40), vt.dbl(41)));
      } else if (type == 'SEQEND') {
        _readTags();
        break;
      } else {
        _pushBack();
        break;
      }
    }
    return e;
  }

  SplineEntity _spline(_Tags t) {
    final e = SplineEntity();
    final flags = t.integer(70);
    e.closed = (flags & 1) != 0;
    e.periodic = (flags & 2) != 0;
    e.rational = (flags & 4) != 0;
    e.degree = t.integer(71, 3);
    double? cx, fx;
    for (var i = 0; i < t.length; i++) {
      final c = t.codes[i];
      switch (c) {
        case 40:
          e.knots.add(t.dblAt(i));
          break;
        case 41:
          e.weights.add(t.dblAt(i));
          break;
        case 10:
          cx = t.dblAt(i);
          break;
        case 20:
          if (cx != null) e.controlPoints.add(Vec2(cx, t.dblAt(i)));
          cx = null;
          break;
        case 11:
          fx = t.dblAt(i);
          break;
        case 21:
          if (fx != null) e.fitPoints.add(Vec2(fx, t.dblAt(i)));
          fx = null;
          break;
      }
    }
    return e;
  }

  TextEntity _text(_Tags t, bool attrib) {
    final e = TextEntity();
    e.text = decodeCadEscapes(t.str(1) ?? '');
    e.insert = t.point(10);
    if (t.has(11)) e.alignPoint = t.point(11);
    e.height = t.dbl(40, 1);
    e.rotation = degToRad(t.dbl(50));
    e.widthFactor = t.dbl(41, 1);
    e.oblique = degToRad(t.dbl(51));
    e.style = t.str(7)?.trim() ?? 'STANDARD';
    final gen = t.integer(71);
    e.mirrorX = (gen & 2) != 0;
    e.mirrorY = (gen & 4) != 0;
    final h = t.integer(72);
    e.hAlign = TextHAlign.values[h.clamp(0, 5)];
    final v = attrib ? t.integer(74) : _textVAlign(t);
    e.vAlign = TextVAlign.values[v.clamp(0, 3)];
    if (attrib) {
      e.tag = t.str(2)?.trim() ?? '';
      if ((t.integer(70) & 1) != 0) e.invisible = true;
    }
    _applyStyle(e);
    return e;
  }

  /// TEXT'te 73 kodu ikinci AcDbText alt sınıfındadır; ilk 73 yok sayılmaz
  /// çünkü TEXT'te yalnızca bir tane bulunur.
  int _textVAlign(_Tags t) => t.integer(73);

  void _applyStyle(TextEntity e) {
    final st = doc.textStyle(e.style);
    if (st == null) return;
    if (e.widthFactor == 1 && st.widthFactor != 1) e.widthFactor = st.widthFactor;
  }

  MTextEntity _mtext(_Tags t) {
    final e = MTextEntity();
    final sb = StringBuffer();
    for (var i = 0; i < t.length; i++) {
      if (t.codes[i] == 3) sb.write(t.values[i]);
    }
    for (var i = 0; i < t.length; i++) {
      if (t.codes[i] == 1) sb.write(t.values[i]);
    }
    e.text = sb.toString();
    e.insert = t.point(10);
    e.height = t.dbl(40, 1);
    e.width = t.dbl(41);
    e.attachment = t.integer(71, 1).clamp(1, 9);
    e.lineSpacing = t.dbl(44, 1);
    e.style = t.str(7)?.trim() ?? 'STANDARD';
    if (t.has(11)) {
      final d = t.point(11);
      e.rotation = math.atan2(d.y, d.x);
    } else {
      e.rotation = degToRad(t.dbl(50));
    }
    return e;
  }

  InsertEntity _insert(_Tags t) {
    final e = InsertEntity();
    e.blockName = t.str(2)?.trim() ?? '';
    e.insert = t.point(10);
    e.scaleX = t.dbl(41, 1);
    e.scaleY = t.dbl(42, 1);
    e.rotation = degToRad(t.dbl(50));
    e.columns = math.max(1, t.integer(70, 1));
    e.rows = math.max(1, t.integer(71, 1));
    e.columnSpacing = t.dbl(44);
    e.rowSpacing = t.dbl(45);
    if (t.integer(66) == 1) {
      while (_next()) {
        if (_code != 0) continue;
        final type = _value.trim();
        if (type == 'ATTRIB') {
          final at = _readTags();
          final a = _text(at, true);
          _common(a, at);
          e.attributes.add(a);
        } else if (type == 'SEQEND') {
          _readTags();
          break;
        } else {
          _pushBack();
          break;
        }
      }
    }
    return e;
  }

  DimensionEntity _dimension(_Tags t) {
    final e = DimensionEntity();
    e.blockName = t.str(2)?.trim() ?? '';
    e.dimType = t.integer(70);
    e.defPoint = t.point(10);
    e.textMid = t.point(11);
    e.p1 = t.point(13);
    e.p2 = t.point(14);
    e.p3 = t.point(15);
    e.p4 = t.point(16);
    e.measurement = t.dbl(42);
    e.text = t.str(1) ?? '';
    e.rotation = degToRad(t.dbl(50));
    return e;
  }

  LeaderEntity _leader(_Tags t) {
    final e = LeaderEntity();
    e.arrow = t.integer(71, 1) != 0;
    e.spline = t.integer(72) == 1;
    double? x;
    for (var i = 0; i < t.length; i++) {
      if (t.codes[i] == 10) x = t.dblAt(i);
      if (t.codes[i] == 20 && x != null) {
        e.vertices.add(Vec2(x, t.dblAt(i)));
        x = null;
      }
    }
    return e;
  }

  ImageEntity _image(_Tags t, bool wipeout) {
    final e = ImageEntity()..wipeout = wipeout;
    final o = t.point(10);
    final u = t.point(11);
    final v = t.point(12);
    final w = t.dbl(13, 1), h = t.dbl(23, 1);
    final uu = u * w, vv = v * h;
    e.boundary = [o, o + uu, o + uu + vv, o + vv, o];
    return e;
  }

  // ----------------------------------------------------------------- HATCH
  HatchEntity _hatch(_Tags t) {
    final e = HatchEntity();
    var i = 0;
    final n = t.length;
    // Başlık kısmı: 91 (döngü sayısı) gelene kadar
    while (i < n && t.codes[i] != 91) {
      switch (t.codes[i]) {
        case 2:
          e.patternName = t.values[i].trim();
          break;
        case 70:
          e.solid = t.intAt(i) == 1;
          break;
        case 30:
          e.elevation = t.dblAt(i);
          break;
      }
      i++;
    }
    if (i >= n) return e;
    final loopCount = t.intAt(i);
    i++;
    const tol = 0.0; // tolerans çizim aşamasında belirlenemez; uyarlanır
    for (var l = 0; l < loopCount && i < n; l++) {
      // 92: döngü tipi
      while (i < n && t.codes[i] != 92) {
        i++;
      }
      if (i >= n) break;
      final flags = t.intAt(i);
      i++;
      final pts = <Vec2>[];
      if ((flags & 2) != 0) {
        // Polyline döngüsü
        var hasBulge = false;
        var count = 0;
        while (i < n && t.codes[i] != 93) {
          if (t.codes[i] == 72) hasBulge = t.intAt(i) != 0;
          i++;
        }
        if (i < n) {
          count = t.intAt(i);
          i++;
        }
        final verts = <Vec2>[];
        final bulges = <double>[];
        for (var v = 0; v < count && i < n; v++) {
          double x = 0, y = 0, b = 0;
          if (t.codes[i] == 10) x = t.dblAt(i++);
          if (i < n && t.codes[i] == 20) y = t.dblAt(i++);
          if (hasBulge && i < n && t.codes[i] == 42) b = t.dblAt(i++);
          verts.add(Vec2(x, y));
          bulges.add(b);
        }
        if (verts.isNotEmpty) {
          pts.add(verts[0]);
          for (var v = 0; v < verts.length; v++) {
            final next = verts[(v + 1) % verts.length];
            if (v == verts.length - 1 && next.distanceTo(verts[v]) < 1e-12) break;
            bulgeArc(verts[v], next, bulges[v], tol, pts);
          }
        }
      } else {
        // Kenar döngüsü
        var edgeCount = 0;
        if (i < n && t.codes[i] == 93) {
          edgeCount = t.intAt(i);
          i++;
        }
        for (var ed = 0; ed < edgeCount && i < n; ed++) {
          while (i < n && t.codes[i] != 72) {
            i++;
          }
          if (i >= n) break;
          final et = t.intAt(i);
          i++;
          final edgePts = <Vec2>[];
          i = _hatchEdge(t, i, et, edgePts);
          if (edgePts.isEmpty) continue;
          if (pts.isNotEmpty && pts.last.distanceTo(edgePts.first) < 1e-9) {
            pts.addAll(edgePts.skip(1));
          } else {
            pts.addAll(edgePts);
          }
        }
      }
      // Kaynak nesne referansları (97 + 330'lar) atlanır
      if (pts.length >= 2) e.loops.add(HatchLoop(pts, flags));
    }
    // Desen tanımı
    double angle = 0, bx = 0, by = 0, ox = 0, oy = 0;
    List<double> dashes = [];
    var inPattern = false;
    void flushLine() {
      if (inPattern) {
        e.patternLines.add(HatchPatternLine(
            degToRad(angle), Vec2(bx, by), Vec2(ox, oy), List.of(dashes)));
      }
      dashes = [];
      inPattern = false;
    }

    for (; i < n; i++) {
      final c = t.codes[i];
      switch (c) {
        case 52:
          e.patternAngle = degToRad(t.dblAt(i));
          break;
        case 41:
          e.patternScale = t.dblAt(i);
          break;
        case 53:
          flushLine();
          inPattern = true;
          angle = t.dblAt(i);
          break;
        case 43:
          bx = t.dblAt(i);
          break;
        case 44:
          by = t.dblAt(i);
          break;
        case 45:
          ox = t.dblAt(i);
          break;
        case 46:
          oy = t.dblAt(i);
          break;
        case 49:
          dashes.add(t.dblAt(i));
          break;
        case 450:
          e.gradient = t.intAt(i) != 0;
          break;
        case 421:
          final col = 0xFF000000 | (t.intAt(i) & 0xFFFFFF);
          if (e.gradientColor1 == null) {
            e.gradientColor1 = col;
          } else {
            e.gradientColor2 ??= col;
          }
          break;
        case 98: // tohum noktaları: desen bitti
        case 47:
          flushLine();
          break;
      }
    }
    flushLine();
    return e;
  }

  /// Tarama sınır kenarı okur; yeni indeksi döndürür.
  int _hatchEdge(_Tags t, int i, int type, List<Vec2> out) {
    final n = t.length;
    double get(int code) {
      if (i < n && t.codes[i] == code) return t.dblAt(i++);
      return 0;
    }

    switch (type) {
      case 1: // doğru
        final x1 = get(10), y1 = get(20), x2 = get(11), y2 = get(21);
        out
          ..add(Vec2(x1, y1))
          ..add(Vec2(x2, y2));
        break;
      case 2: // yay
        final cx = get(10), cy = get(20), r = get(40);
        final sa = get(50), ea = get(51);
        final ccw = i < n && t.codes[i] == 73 ? t.intAt(i++) != 0 : true;
        if (ccw) {
          out.addAll(arcPoints(Vec2(cx, cy), r, degToRad(sa), degToRad(ea), 0));
        } else {
          out.addAll(arcPoints(Vec2(cx, cy), r, degToRad(-sa), degToRad(-ea), 0,
              ccw: false));
        }
        break;
      case 3: // elips yayı
        final cx = get(10), cy = get(20), mx = get(11), my = get(21);
        final ratio = get(40);
        final sa = get(50), ea = get(51);
        final ccw = i < n && t.codes[i] == 73 ? t.intAt(i++) != 0 : true;
        // Açılar parametre açısı olarak derecedir
        final s = degToRad(sa), en = degToRad(ea);
        if (ccw) {
          out.addAll(ellipsePoints(Vec2(cx, cy), Vec2(mx, my), ratio, s, en, 0));
        } else {
          out.addAll(ellipsePoints(Vec2(cx, cy), Vec2(mx, my), ratio, -s, -en, 0,
              ccw: false));
        }
        break;
      case 4: // spline
        var degree = 3;
        var rational = false;
        var nKnots = 0, nCtrl = 0;
        if (i < n && t.codes[i] == 94) degree = t.intAt(i++);
        if (i < n && t.codes[i] == 73) rational = t.intAt(i++) != 0;
        if (i < n && t.codes[i] == 74) i++;
        if (i < n && t.codes[i] == 95) nKnots = t.intAt(i++);
        if (i < n && t.codes[i] == 96) nCtrl = t.intAt(i++);
        final knots = <double>[];
        for (var k = 0; k < nKnots && i < n && t.codes[i] == 40; k++) {
          knots.add(t.dblAt(i++));
        }
        final ctrl = <Vec2>[];
        final w = <double>[];
        for (var k = 0; k < nCtrl && i < n; k++) {
          final x = get(10), y = get(20);
          ctrl.add(Vec2(x, y));
          if (i < n && t.codes[i] == 42) w.add(t.dblAt(i++));
        }
        final fit = <Vec2>[];
        if (i < n && t.codes[i] == 97) {
          final nFit = t.intAt(i++);
          for (var k = 0; k < nFit && i < n; k++) {
            final x = get(11), y = get(21);
            fit.add(Vec2(x, y));
          }
        }
        // Teğetler (12/22, 13/23) atlanır
        while (i < n && (t.codes[i] == 12 || t.codes[i] == 22 || t.codes[i] == 13 || t.codes[i] == 23)) {
          i++;
        }
        if (ctrl.length >= 2) {
          out.addAll(nurbsPoints(degree, knots, ctrl, rational ? w : const [], 0, 0));
        } else if (fit.length >= 2) {
          out.addAll(fitPointsCurve(fit, false));
        }
        break;
    }
    return i;
  }
}
