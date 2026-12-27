import '../geometry/geometry.dart';
import 'colors.dart';
import 'entities.dart';

class Layer {
  final String name;
  int aci = 7;
  int? trueColor;
  String linetype = 'CONTINUOUS';
  int lineweight = -3;

  /// Kapalı (off): ACI negatif olarak saklanır.
  bool on = true;
  bool frozen = false;
  bool locked = false;
  bool plot = true;

  Layer(this.name);

  int get argb => trueColor != null ? trueColorToArgb(trueColor!) : aciToArgb(aci);
  bool get visible => on && !frozen;
}

class Linetype {
  final String name;
  String description = '';

  /// Pozitif: çizgi, negatif: boşluk, 0: nokta.
  List<double> pattern = [];
  Linetype(this.name);

  double get patternLength =>
      pattern.fold(0.0, (s, e) => s + e.abs());
  bool get isContinuous => pattern.isEmpty || patternLength <= 0;
}

class CadTextStyle {
  final String name;
  String font = '';
  String bigFont = '';
  double height = 0;
  double widthFactor = 1;
  double oblique = 0;
  CadTextStyle(this.name);
}

class Block {
  final String name;
  Vec2 basePoint = Vec2.zero;
  int flags = 0;
  List<Entity> entities = [];
  Block(this.name);

  bool get isXref => (flags & 4) != 0;
  bool get isAnonymous => (flags & 1) != 0 || name.startsWith('*');
}

/// Bir CAD çiziminin formatdan bağımsız bellek içi modeli.
class CadDocument {
  /// Dosya formatı sürümü, örn. AC1032 (2018).
  String version = '';
  String codepage = '';
  int insUnits = 0;
  double ltScale = 1;
  Vec2? extMin;
  Vec2? extMax;
  Vec2 insBase = Vec2.zero;

  final Map<String, Layer> layers = {};
  final Map<String, Linetype> linetypes = {};
  final Map<String, CadTextStyle> textStyles = {};
  final Map<String, Block> blocks = {};

  /// Model alanı nesneleri
  final List<Entity> entities = [];

  /// Kağıt alanı nesneleri
  final List<Entity> paperEntities = [];

  /// Okuma sırasında karşılaşılan uyarılar
  final List<String> warnings = [];

  Layer layer(String name) {
    final key = name.toUpperCase();
    return layers[key] ??= Layer(name);
  }

  Block? block(String name) => blocks[name.toUpperCase()];
  Linetype? linetype(String name) => linetypes[name.toUpperCase()];
  CadTextStyle? textStyle(String name) => textStyles[name.toUpperCase()];

  void addLayer(Layer l) => layers[l.name.toUpperCase()] = l;
  void addBlock(Block b) => blocks[b.name.toUpperCase()] = b;
  void addLinetype(Linetype l) => linetypes[l.name.toUpperCase()] = l;
  void addTextStyle(CadTextStyle s) => textStyles[s.name.toUpperCase()] = s;

  /// Nesne türlerine göre sayım (bilgi ekranı için).
  Map<String, int> entityStats() {
    final m = <String, int>{};
    for (final e in entities) {
      m[e.typeName] = (m[e.typeName] ?? 0) + 1;
    }
    return m;
  }

  String get versionName => acadVersionName(version);
}

String acadVersionName(String v) {
  const names = {
    'AC1006': 'R10',
    'AC1009': 'R11/R12',
    'AC1012': 'R13',
    'AC1014': 'R14',
    'AC1015': 'AutoCAD 2000',
    'AC1018': 'AutoCAD 2004',
    'AC1021': 'AutoCAD 2007',
    'AC1024': 'AutoCAD 2010',
    'AC1027': 'AutoCAD 2013',
    'AC1032': 'AutoCAD 2018',
  };
  return names[v] ?? (v.isEmpty ? 'Bilinmiyor' : v);
}

String insUnitsName(int u) {
  const names = {
    0: 'Birimsiz',
    1: 'İnç',
    2: 'Fit',
    3: 'Mil',
    4: 'Milimetre',
    5: 'Santimetre',
    6: 'Metre',
    7: 'Kilometre',
    8: 'Mikroinç',
    9: 'Mil (1/1000 inç)',
    10: 'Yarda',
    14: 'Desimetre',
  };
  return names[u] ?? 'Birim $u';
}
