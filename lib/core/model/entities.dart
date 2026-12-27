import '../geometry/geometry.dart';
import 'colors.dart';

/// Tüm çizim nesnelerinin ortak özellikleri.
///
/// Model, dosya formatından (DXF/DWG) bağımsızdır: her iki okuyucu da
/// aynı nesneleri üretir, çizim motoru yalnızca bu modeli bilir.
abstract class Entity {
  String layer = '0';

  /// ACI rengi: 256 = KATMANA GÖRE, 0 = BLOĞA GÖRE.
  int aci = aciByLayer;

  /// Gerçek renk (0xRRGGBB) varsa ACI'nin önüne geçer.
  int? trueColor;
  String linetype = 'BYLAYER';
  double linetypeScale = 1.0;

  /// Çizgi kalınlığı (mm*100). -1 katmana göre, -2 bloğa göre, -3 varsayılan.
  int lineweight = -1;
  bool invisible = false;
  bool paperSpace = false;
  String handle = '';

  /// Nesne koordinat sistemi (ekstrüzyon yönü).
  Vec3 extrusion = Vec3.zAxis;

  String get typeName;
}

class LineEntity extends Entity {
  Vec2 start = Vec2.zero;
  Vec2 end = Vec2.zero;
  @override
  String get typeName => 'LINE';
}

class PointEntity extends Entity {
  Vec2 position = Vec2.zero;
  @override
  String get typeName => 'POINT';
}

class CircleEntity extends Entity {
  Vec2 center = Vec2.zero;
  double radius = 0;
  @override
  String get typeName => 'CIRCLE';
}

class ArcEntity extends Entity {
  Vec2 center = Vec2.zero;
  double radius = 0;

  /// Radyan, saat yönü tersine.
  double startAngle = 0;
  double endAngle = 0;
  @override
  String get typeName => 'ARC';
}

class EllipseEntity extends Entity {
  Vec2 center = Vec2.zero;

  /// Büyük eksen uç noktası (merkeze göre).
  Vec2 majorAxis = const Vec2(1, 0);
  double ratio = 1;
  double startParam = 0;
  double endParam = twoPi;
  @override
  String get typeName => 'ELLIPSE';
}

class PolyVertex {
  final Vec2 p;
  final double bulge;
  final double startWidth;
  final double endWidth;
  const PolyVertex(this.p, [this.bulge = 0, this.startWidth = 0, this.endWidth = 0]);
}

/// LWPOLYLINE ve 2B/3B POLYLINE ortak gösterimi.
class PolylineEntity extends Entity {
  List<PolyVertex> vertices = [];
  bool closed = false;
  double constantWidth = 0;
  double elevation = 0;

  /// 3B polyline ise koordinatlar WCS'dedir (OCS uygulanmaz).
  bool is3d = false;

  /// Çokgen ağ (mesh) / yüzey ağı: [meshM] x [meshN] köşe.
  int meshM = 0;
  int meshN = 0;
  bool meshClosedM = false;
  bool meshClosedN = false;

  /// Çokyüzlü ağ (polyface) yüzleri: köşe indisleri (1 tabanlı, negatif = gizli kenar).
  List<List<int>> faces = [];

  @override
  String get typeName => 'POLYLINE';
}

class SplineEntity extends Entity {
  int degree = 3;
  bool closed = false;
  bool periodic = false;
  bool rational = false;
  List<double> knots = [];
  List<Vec2> controlPoints = [];
  List<double> weights = [];
  List<Vec2> fitPoints = [];
  @override
  String get typeName => 'SPLINE';
}

/// SOLID / TRACE / 3DFACE: 3-4 köşeli yüz.
class SolidEntity extends Entity {
  List<Vec2> corners = [];

  /// true: içi dolu (SOLID/TRACE), false: sadece kenarlar (3DFACE)
  bool filled = true;

  /// 3DFACE gizli kenar bayrakları
  int invisibleEdges = 0;
  @override
  String get typeName => filled ? 'SOLID' : '3DFACE';
}

enum TextHAlign { left, center, right, aligned, middle, fit }

enum TextVAlign { baseline, bottom, middle, top }

class TextEntity extends Entity {
  String text = '';
  Vec2 insert = Vec2.zero;
  Vec2? alignPoint;
  double height = 1;
  double rotation = 0; // radyan
  double widthFactor = 1;
  double oblique = 0; // radyan
  String style = 'STANDARD';
  TextHAlign hAlign = TextHAlign.left;
  TextVAlign vAlign = TextVAlign.baseline;
  bool mirrorX = false;
  bool mirrorY = false;

  /// ATTRIB/ATTDEF için etiket
  String? tag;
  @override
  String get typeName => tag == null ? 'TEXT' : 'ATTRIB';
}

class MTextEntity extends Entity {
  String text = ''; // ham MTEXT içeriği (biçim kodları dahil)
  Vec2 insert = Vec2.zero;
  double height = 1;
  double width = 0; // 0 = sarma yok
  double rotation = 0;

  /// 1..9: Üst-Sol, Üst-Orta, Üst-Sağ, Orta-Sol, ... Alt-Sağ
  int attachment = 1;
  double lineSpacing = 1;
  String style = 'STANDARD';
  @override
  String get typeName => 'MTEXT';
}

class InsertEntity extends Entity {
  String blockName = '';
  Vec2 insert = Vec2.zero;
  double scaleX = 1, scaleY = 1;
  double rotation = 0;
  int columns = 1, rows = 1;
  double columnSpacing = 0, rowSpacing = 0;
  List<TextEntity> attributes = [];
  @override
  String get typeName => 'INSERT';
}

/// Ölçülendirme: görünümü genelde anonim bir blokta (*D..) saklıdır.
class DimensionEntity extends Entity {
  String blockName = '';
  int dimType = 0;
  Vec2 defPoint = Vec2.zero;
  Vec2 textMid = Vec2.zero;
  Vec2 p1 = Vec2.zero, p2 = Vec2.zero, p3 = Vec2.zero, p4 = Vec2.zero;
  double measurement = 0;
  String text = '';
  double rotation = 0;
  @override
  String get typeName => 'DIMENSION';
}

class LeaderEntity extends Entity {
  List<Vec2> vertices = [];
  bool arrow = true;
  bool spline = false;
  @override
  String get typeName => 'LEADER';
}

/// XLINE (sonsuz doğru) ve RAY (ışın).
class XLineEntity extends Entity {
  Vec2 base = Vec2.zero;
  Vec2 direction = const Vec2(1, 0);
  bool ray = false;
  @override
  String get typeName => ray ? 'RAY' : 'XLINE';
}

/// Tarama sınır döngüsü: önceden çokgene çevrilmiş noktalar (OCS).
class HatchLoop {
  final List<Vec2> points;
  final int flags;
  HatchLoop(this.points, this.flags);
}

class HatchPatternLine {
  final double angle; // radyan
  final Vec2 base;
  final Vec2 offset;
  final List<double> dashes;
  HatchPatternLine(this.angle, this.base, this.offset, this.dashes);
}

class HatchEntity extends Entity {
  String patternName = '';
  bool solid = false;
  double elevation = 0;
  List<HatchLoop> loops = [];
  List<HatchPatternLine> patternLines = [];
  double patternScale = 1;
  double patternAngle = 0;

  /// Degrade dolgu ise iki renk (ARGB)
  bool gradient = false;
  int? gradientColor1;
  int? gradientColor2;
  @override
  String get typeName => 'HATCH';
}

/// Raster görüntü / wipeout gibi henüz çizilmeyen ama sınırı gösterilen nesneler.
class ImageEntity extends Entity {
  List<Vec2> boundary = [];
  bool wipeout = false;
  @override
  String get typeName => wipeout ? 'WIPEOUT' : 'IMAGE';
}

/// Okuyucunun tanıdığı ama çizmediği nesneler (istatistik için).
class UnsupportedEntity extends Entity {
  final String name;
  UnsupportedEntity(this.name);
  @override
  String get typeName => name;
}
