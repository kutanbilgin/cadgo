import 'package:material_ui/material_ui.dart';
import '../l10n/i18n.dart';

/// Tasarımdaki koyu tema ve camgöbeği vurgu renkleri.
class CG {
  static const bg = Color(0xFF0A0F14);
  static const surface = Color(0xFF111820);
  static const card = Color(0xFF151E27);
  static const cardHi = Color(0xFF1B2631);
  static const border = Color(0xFF23303C);
  static const cyan = Color(0xFF1ED6E6);
  static const cyanDim = Color(0xFF0E5E66);
  static const text = Color(0xFFE8EEF3);
  static const textDim = Color(0xFF8A99A8);
  static const danger = Color(0xFFFF5C6C);
  static const warning = Color(0xFFFFB547);
  static const dwg = Color(0xFF2F8CFF);
  static const dxf = Color(0xFF19C37D);
  static const canvasDark = Color(0xFF0D141B);
  static const canvasLight = Color(0xFFFFFFFF);

  static ThemeData theme() {
    final base = ThemeData(
      brightness: Brightness.dark,
      useMaterial3: true,
      colorScheme: const ColorScheme.dark(
        primary: cyan,
        onPrimary: Color(0xFF00262B),
        secondary: cyan,
        surface: surface,
        onSurface: text,
        error: danger,
      ),
      scaffoldBackgroundColor: bg,
    );
    return base.copyWith(
      appBarTheme: const AppBarTheme(
        backgroundColor: bg,
        foregroundColor: text,
        elevation: 0,
        scrolledUnderElevation: 0,
        centerTitle: false,
        titleTextStyle: TextStyle(color: text, fontSize: 20, fontWeight: FontWeight.w700),
      ),
      cardTheme: CardThemeData(
        color: card,
        elevation: 0,
        margin: EdgeInsets.zero,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(16),
          side: const BorderSide(color: border),
        ),
      ),
      dividerTheme: const DividerThemeData(color: border, thickness: 1, space: 1),
      bottomSheetTheme: const BottomSheetThemeData(
        backgroundColor: surface,
        showDragHandle: true,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.vertical(top: Radius.circular(20))),
      ),
      dialogTheme: DialogThemeData(
        backgroundColor: surface,
        shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(18)),
      ),
      snackBarTheme: const SnackBarThemeData(
        behavior: SnackBarBehavior.floating,
        backgroundColor: cardHi,
        contentTextStyle: TextStyle(color: text),
      ),
      inputDecorationTheme: InputDecorationTheme(
        filled: true,
        fillColor: card,
        hintStyle: const TextStyle(color: textDim),
        border: OutlineInputBorder(
          borderRadius: BorderRadius.circular(14),
          borderSide: const BorderSide(color: border),
        ),
        enabledBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(14),
          borderSide: const BorderSide(color: border),
        ),
        focusedBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(14),
          borderSide: const BorderSide(color: cyan),
        ),
      ),
      switchTheme: SwitchThemeData(
        thumbColor: WidgetStateProperty.resolveWith(
            (s) => s.contains(WidgetState.selected) ? const Color(0xFF00262B) : textDim),
        trackColor: WidgetStateProperty.resolveWith(
            (s) => s.contains(WidgetState.selected) ? cyan : border),
        trackOutlineColor: const WidgetStatePropertyAll(Colors.transparent),
      ),
      filledButtonTheme: FilledButtonThemeData(
        style: FilledButton.styleFrom(
          backgroundColor: cyan,
          foregroundColor: const Color(0xFF00262B),
          minimumSize: const Size(0, 52),
          textStyle: const TextStyle(fontSize: 16, fontWeight: FontWeight.w700),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
        ),
      ),
      outlinedButtonTheme: OutlinedButtonThemeData(
        style: OutlinedButton.styleFrom(
          foregroundColor: text,
          minimumSize: const Size(0, 52),
          side: const BorderSide(color: border, width: 1.2),
          textStyle: const TextStyle(fontSize: 16, fontWeight: FontWeight.w600),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(14)),
        ),
      ),
      textButtonTheme: TextButtonThemeData(style: TextButton.styleFrom(foregroundColor: cyan)),
    );
  }
}

/// Dile göre sayı biçimi: İngilizcede 12,000.50; Türkçe, Almanca ve
/// İspanyolcada 12.000,50; Rusçada 12 000,50.
String fmtNum(double v, [int digits = 2]) {
  if (!v.isFinite) return '—';
  final (dec, group) = switch (I18n.lang) {
    'en' => ('.', ','),
    'ru' => (',', '\u00A0'),
    _ => (',', '.'),
  };
  final s = v.abs().toStringAsFixed(digits);
  final dot = s.indexOf('.');
  final intPart = dot < 0 ? s : s.substring(0, dot);
  final frac = dot < 0 ? '' : '$dec${s.substring(dot + 1)}';
  final b = StringBuffer();
  for (var i = 0; i < intPart.length; i++) {
    if (i > 0 && (intPart.length - i) % 3 == 0) b.write(group);
    b.write(intPart[i]);
  }
  return '${v < 0 && double.parse(s) != 0 ? '-' : ''}$b$frac';
}

String fmtSize(int bytes) {
  if (bytes < 1024) return '$bytes B';
  if (bytes < 1024 * 1024) return '${fmtNum(bytes / 1024, 1)} KB';
  if (bytes < 1024 * 1024 * 1024) return '${fmtNum(bytes / 1024 / 1024, 1)} MB';
  return '${fmtNum(bytes / 1024 / 1024 / 1024, 2)} GB';
}

String fmtDate(DateTime d) {
  const allMonths = {
    'tr': ['Oca', 'Şub', 'Mar', 'Nis', 'May', 'Haz', 'Tem', 'Ağu', 'Eyl', 'Eki', 'Kas', 'Ara'],
    'en': ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'],
    'de': ['Jan.', 'Feb.', 'März', 'Apr.', 'Mai', 'Juni', 'Juli', 'Aug.', 'Sep.', 'Okt.', 'Nov.', 'Dez.'],
    'ru': ['янв.', 'февр.', 'мар.', 'апр.', 'мая', 'июн.', 'июл.', 'авг.', 'сент.', 'окт.', 'нояб.', 'дек.'],
    'es': ['ene', 'feb', 'mar', 'abr', 'may', 'jun', 'jul', 'ago', 'sept', 'oct', 'nov', 'dic'],
  };
  final months = allMonths[I18n.lang] ?? allMonths['tr']!;
  final now = DateTime.now();
  String two(int v) => v.toString().padLeft(2, '0');
  if (d.year == now.year && d.month == now.month && d.day == now.day) {
    return trf('Bugün {0}', ['${two(d.hour)}:${two(d.minute)}']);
  }
  final y = now.subtract(const Duration(days: 1));
  if (d.year == y.year && d.month == y.month && d.day == y.day) {
    return trf('Dün {0}', ['${two(d.hour)}:${two(d.minute)}']);
  }
  if (I18n.lang == 'en') return '${months[d.month - 1]} ${d.day}, ${d.year}';
  if (I18n.lang == 'de') return '${d.day}. ${months[d.month - 1]} ${d.year}';
  return '${d.day} ${months[d.month - 1]} ${d.year}';
}

/// Dosya biçimi rozeti (DWG mavi, DXF yeşil).
class FormatBadge extends StatelessWidget {
  final String format;
  final double size;
  const FormatBadge(this.format, {super.key, this.size = 46});

  @override
  Widget build(BuildContext context) {
    final f = format.toUpperCase();
    final c = f == 'DWG' ? CG.dwg : CG.dxf;
    return Container(
      width: size,
      height: size,
      decoration: BoxDecoration(
        color: c.withValues(alpha: 0.14),
        borderRadius: BorderRadius.circular(12),
        border: Border.all(color: c.withValues(alpha: 0.5)),
      ),
      alignment: Alignment.center,
      child: Text(f,
          style: TextStyle(color: c, fontWeight: FontWeight.w800, fontSize: size * 0.26, letterSpacing: 0.5)),
    );
  }
}

/// Pro rozeti
class ProBadge extends StatelessWidget {
  const ProBadge({super.key});
  @override
  Widget build(BuildContext context) => Container(
        padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
        decoration: BoxDecoration(color: CG.cyan, borderRadius: BorderRadius.circular(6)),
        child: const Text('PRO',
            style: TextStyle(color: Color(0xFF00262B), fontSize: 10, fontWeight: FontWeight.w900)),
      );
}

void showMessage(BuildContext context, String msg, {bool error = false}) {
  ScaffoldMessenger.of(context)
    ..hideCurrentSnackBar()
    ..showSnackBar(SnackBar(
      content: Row(children: [
        Icon(error ? Icons.error_outline : Icons.check_circle_outline,
            color: error ? CG.danger : CG.cyan, size: 20),
        const SizedBox(width: 10),
        Expanded(child: Text(msg)),
      ]),
      duration: Duration(seconds: error ? 5 : 2),
    ));
}

/// Giriş kutuları için gruplamasız biçim (ör. 2500,5).
String fmtPlain(double v, [int digits = 3]) {
  var s = v.toStringAsFixed(digits);
  if (s.contains('.')) s = s.replaceAll(RegExp(r'0+$'), '').replaceAll(RegExp(r'\.$'), '');
  return s.replaceAll('.', ',');
}

/// Kullanıcı girdisini sayıya çevirir: "2,5", "2.5", "1.250,75" kabul edilir.
double? parseNum(String input) {
  var s = input.trim().replaceAll(' ', '');
  if (s.isEmpty) return null;
  if (s.contains(',')) s = s.replaceAll('.', '').replaceAll(',', '.');
  final v = double.tryParse(s);
  return v != null && v.isFinite ? v : null;
}
