import 'dart:typed_data';

import '../geometry/geometry.dart';

/// Çizime hazır, formattan bağımsız sahne.
///
/// Tüm geometri, büyük koordinatlarda hassasiyet kaybı olmaması için her
/// parti kendi [originX]/[originY] noktasına göre Float32 olarak tutulur.

class LineBatch {
  final int color; // ARGB (kForeground olabilir)
  final int key; // görünürlük anahtarı
  final double originX, originY;

  /// x1,y1,x2,y2,... (başlangıca göre)
  final Float32List segments;
  final BBox bbox;
  LineBatch(this.color, this.key, this.originX, this.originY, this.segments, this.bbox);
  int get segmentCount => segments.length ~/ 4;
}

class PointBatch {
  final int color;
  final int key;
  final double originX, originY;
  final Float32List points;
  final BBox bbox;
  PointBatch(this.color, this.key, this.originX, this.originY, this.points, this.bbox);
}

/// Dolgu: halkalar çift-tek (even-odd) kuralıyla doldurulur.
class FillItem {
  final int color;
  final int key;
  final double originX, originY;
  final List<Float32List> rings;
  final BBox bbox;
  final double alpha;
  FillItem(this.color, this.key, this.originX, this.originY, this.rings, this.bbox,
      [this.alpha = 1]);
}

enum TextVMode { baseline, bottom, middle, top, blockTop, blockMiddle, blockBottom }

/// Metin: yerel koordinatlarda 1 birim = metin yüksekliği, taban çizgisi y=0.
class TextItem {
  final String text;
  final Mat2D basis; // yerel -> dünya
  final double hAnchor; // 0 sol, 0.5 orta, 1 sağ
  final TextVMode vMode;
  final double wrapWidth; // yerel birim, 0 = yok
  final double fitWidth; // yerel birim, 0 = yok (hizalı/sığdır)
  final double lineSpacing;
  final int color;
  final int key;
  final BBox bbox;
  final double worldHeight;
  TextItem({
    required this.text,
    required this.basis,
    required this.hAnchor,
    required this.vMode,
    required this.wrapWidth,
    required this.fitWidth,
    required this.lineSpacing,
    required this.color,
    required this.key,
    required this.bbox,
    required this.worldHeight,
  });
}

class SceneLayer {
  final String name;
  final int color;
  bool visible;
  final bool frozen;
  final bool locked;
  SceneLayer(this.name, this.color, this.visible, this.frozen, {this.locked = false});
}

class Scene {
  final List<LineBatch> lines;
  final List<PointBatch> points;
  final List<FillItem> fills;
  final List<TextItem> texts;
  final List<SceneLayer> layers;

  /// Görünürlük anahtarları: her biri katman indisleri listesi.
  final List<List<int>> keys;
  final BBox extents;
  final int segmentTotal;

  Scene({
    required this.lines,
    required this.points,
    required this.fills,
    required this.texts,
    required this.layers,
    required this.keys,
    required this.extents,
    required this.segmentTotal,
  });

  /// Katman görünürlüğüne göre anahtar görünürlük tablosu.
  List<bool> computeKeyVisibility() {
    return [
      for (final k in keys) k.every((li) => layers[li].visible),
    ];
  }
}
