import 'dart:convert';
import 'dart:typed_data';

import '../geometry/geometry.dart';
import 'scene.dart';
import '../../l10n/i18n.dart';

/// Rust çekirdeğinin ürettiği "CGS1" ikili sahnesini çözer.
/// Biçim tanımı: rust/src/scene.rs `encode_scene`.
class SceneDecoder {
  final ByteData _d;
  final Uint8List _bytes;
  int _o = 0;

  SceneDecoder(Uint8List bytes)
      : _bytes = bytes,
        _d = ByteData.sublistView(bytes);

  int _u8() => _d.getUint8(_o++);
  int _u32() {
    final v = _d.getUint32(_o, Endian.little);
    _o += 4;
    return v;
  }

  double _f32() {
    final v = _d.getFloat32(_o, Endian.little);
    _o += 4;
    return v;
  }

  double _f64() {
    final v = _d.getFloat64(_o, Endian.little);
    _o += 8;
    return v;
  }

  String _str() {
    final n = _u32();
    final s = utf8.decode(Uint8List.sublistView(_bytes, _o, _o + n), allowMalformed: true);
    _o += n;
    return s;
  }

  void _pad4() {
    while (_o % 4 != 0) {
      _o++;
    }
  }

  BBox _bbox() => BBox.of(_f64(), _f64(), _f64(), _f64());

  Float32List _floats(int n) {
    // Tampon Dart'a kopyalanmış ve 4 bayta hizalı; hedef platformların
    // hepsi little-endian olduğundan doğrudan görünüm alınır.
    final out = Float32List.sublistView(_bytes, _o, _o + n * 4);
    _o += n * 4;
    return out;
  }

  static Scene decode(Uint8List bytes) => SceneDecoder(bytes)._decode();

  Scene _decode() {
    if (_bytes.length < 4 || utf8.decode(_bytes.sublist(0, 4)) != 'CGS1') {
      throw FormatException(tr('Geçersiz sahne verisi'));
    }
    _o = 4;
    final ext = _bbox();
    final segTotal = _u32();
    final layers = <SceneLayer>[];
    final nl = _u32();
    for (var i = 0; i < nl; i++) {
      final name = _str();
      final argb = _u32();
      final on = _u8() != 0;
      final frozen = _u8() != 0;
      final locked = _u8() != 0;
      _u8();
      layers.add(SceneLayer(name, argb, on && !frozen, frozen, locked: locked));
    }
    final keys = <List<int>>[];
    final nk = _u32();
    for (var i = 0; i < nk; i++) {
      final n = _u32();
      keys.add([for (var j = 0; j < n; j++) _u32()]);
    }
    final lines = <LineBatch>[];
    final nb = _u32();
    for (var i = 0; i < nb; i++) {
      final color = _u32();
      final key = _u32();
      final ox = _f64(), oy = _f64();
      final bb = _bbox();
      final n = _u32();
      _pad4();
      lines.add(LineBatch(color, key, ox, oy, _floats(n), bb));
    }
    final points = <PointBatch>[];
    final np = _u32();
    for (var i = 0; i < np; i++) {
      final color = _u32();
      final key = _u32();
      final ox = _f64(), oy = _f64();
      final bb = _bbox();
      final n = _u32();
      _pad4();
      points.add(PointBatch(color, key, ox, oy, _floats(n), bb));
    }
    final fills = <FillItem>[];
    final nf = _u32();
    for (var i = 0; i < nf; i++) {
      final color = _u32();
      final key = _u32();
      final alpha = _f32();
      final ox = _f64(), oy = _f64();
      final bb = _bbox();
      final nr = _u32();
      final rings = <Float32List>[];
      for (var r = 0; r < nr; r++) {
        final n = _u32();
        _pad4();
        rings.add(_floats(n));
      }
      fills.add(FillItem(color, key, ox, oy, rings, bb, alpha));
    }
    final texts = <TextItem>[];
    final nt = _u32();
    for (var i = 0; i < nt; i++) {
      final text = _str();
      final m = Mat2D(_f64(), _f64(), _f64(), _f64(), _f64(), _f64());
      final hAnchor = _f32();
      final vm = _u8();
      final wrap = _f32();
      final fit = _f32();
      final spacing = _f32();
      final color = _u32();
      final key = _u32();
      final bb = _bbox();
      final wh = _f64();
      texts.add(TextItem(
        text: text,
        basis: m,
        hAnchor: hAnchor,
        vMode: TextVMode.values[vm.clamp(0, TextVMode.values.length - 1)],
        wrapWidth: wrap,
        fitWidth: fit,
        lineSpacing: spacing,
        color: color,
        key: key,
        bbox: bb,
        worldHeight: wh,
      ));
    }
    return Scene(
      lines: lines,
      points: points,
      fills: fills,
      texts: texts,
      layers: layers,
      keys: keys,
      extents: ext,
      segmentTotal: segTotal,
    );
  }
}

/// 3B tel kafes ("CG3D"): merkeze göre Float32 segmentler (6 değer/segment).
class Wire3D {
  final double minX, minY, minZ, maxX, maxY, maxZ;
  final bool has3d;
  final Float32List segs;
  final Uint32List colors;
  Wire3D(this.minX, this.minY, this.minZ, this.maxX, this.maxY, this.maxZ, this.has3d, this.segs,
      this.colors);

  int get count => colors.length;
  double get sizeX => maxX - minX;
  double get sizeY => maxY - minY;
  double get sizeZ => maxZ - minZ;

  static Wire3D decode(Uint8List b) {
    final d = ByteData.sublistView(b);
    if (b.length < 60 || utf8.decode(b.sublist(0, 4)) != 'CG3D') {
      throw FormatException(tr('Geçersiz 3B verisi'));
    }
    var o = 4;
    double f() {
      final v = d.getFloat64(o, Endian.little);
      o += 8;
      return v;
    }

    final v = [f(), f(), f(), f(), f(), f()];
    final has3d = d.getUint32(o, Endian.little) != 0;
    o += 4;
    final n = d.getUint32(o, Endian.little);
    o += 4;
    final segs = Float32List(n * 6);
    for (var i = 0; i < n * 6; i++) {
      segs[i] = d.getFloat32(o, Endian.little);
      o += 4;
    }
    final colors = Uint32List(n);
    for (var i = 0; i < n; i++) {
      colors[i] = d.getUint32(o, Endian.little);
      o += 4;
    }
    return Wire3D(v[0], v[1], v[2], v[3], v[4], v[5], has3d, segs, colors);
  }
}
