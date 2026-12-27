import 'package:flutter/foundation.dart';
import 'package:shared_preferences/shared_preferences.dart';

/// Ölçü birimleri: DXF $INSUNITS kodları.
class DrawingUnit {
  final int code;
  final String name;
  final String symbol;
  const DrawingUnit(this.code, this.name, this.symbol);

  static const all = [
    DrawingUnit(4, 'Milimetre', 'mm'),
    DrawingUnit(5, 'Santimetre', 'cm'),
    DrawingUnit(6, 'Metre', 'm'),
    DrawingUnit(1, 'İnç', 'in'),
    DrawingUnit(2, 'Fit', 'ft'),
  ];

  static DrawingUnit byCode(int c) => all.firstWhere((u) => u.code == c, orElse: () => all[2]);
}

/// Uygulama tercihleri (cihazda saklanır).
class AppSettings extends ChangeNotifier {
  static final AppSettings instance = AppSettings._();
  AppSettings._();

  SharedPreferences? _p;
  bool darkCanvas = true;
  bool grid = true;
  bool snap = true;
  int unitCode = 6;
  String defaultFormat = 'dxf';

  DrawingUnit get unit => DrawingUnit.byCode(unitCode);

  Future<void> load() async {
    final p = _p = await SharedPreferences.getInstance();
    darkCanvas = p.getBool('darkCanvas') ?? true;
    grid = p.getBool('grid') ?? true;
    snap = p.getBool('snap') ?? true;
    unitCode = p.getInt('unit') ?? 6;
    defaultFormat = p.getString('defaultFormat') ?? 'dxf';
    notifyListeners();
  }

  void setDarkCanvas(bool v) {
    darkCanvas = v;
    _p?.setBool('darkCanvas', v);
    notifyListeners();
  }

  void setGrid(bool v) {
    grid = v;
    _p?.setBool('grid', v);
    notifyListeners();
  }

  void setSnap(bool v) {
    snap = v;
    _p?.setBool('snap', v);
    notifyListeners();
  }

  void setUnit(int code) {
    unitCode = code;
    _p?.setInt('unit', code);
    notifyListeners();
  }

  void setDefaultFormat(String f) {
    defaultFormat = f;
    _p?.setString('defaultFormat', f);
    notifyListeners();
  }
}
