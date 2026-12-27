import 'package:flutter/foundation.dart';
import 'package:shared_preferences/shared_preferences.dart';

import '../l10n/i18n.dart';

/// Ölçü birimleri: DXF $INSUNITS kodları.
class DrawingUnit {
  final int code;
  final String _name;
  final String symbol;
  const DrawingUnit(this.code, this._name, this.symbol);

  String get name => tr(_name);

  static const all = [
    DrawingUnit(4, 'Milimetre', 'mm'), // l10n
    DrawingUnit(5, 'Santimetre', 'cm'), // l10n
    DrawingUnit(6, 'Metre', 'm'), // l10n
    DrawingUnit(1, 'İnç', 'in'), // l10n
    DrawingUnit(2, 'Fit', 'ft'), // l10n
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

  /// Dil tercihi: '' = cihaz dili, yoksa 'tr', 'en', 'de', 'ru', 'es'.
  String language = '';

  DrawingUnit get unit => DrawingUnit.byCode(unitCode);

  Future<void> load() async {
    final p = _p = await SharedPreferences.getInstance();
    darkCanvas = p.getBool('darkCanvas') ?? true;
    grid = p.getBool('grid') ?? true;
    snap = p.getBool('snap') ?? true;
    unitCode = p.getInt('unit') ?? 6;
    defaultFormat = p.getString('defaultFormat') ?? 'dxf';
    language = p.getString('language') ?? '';
    I18n.apply(language);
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

  void setLanguage(String code) {
    language = code;
    _p?.setString('language', code);
    I18n.apply(code);
    notifyListeners();
  }
}
