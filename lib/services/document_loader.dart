
import 'package:flutter/foundation.dart';

import '../core/io/dxf/dxf_reader.dart';
import '../core/model/document.dart';
import '../core/scene/scene.dart';
import '../core/scene/scene_builder.dart';

enum CadFormat { dxf, dwg, unknown }

class LoadedDrawing {
  final CadDocument doc;
  final Scene scene;
  final Duration parseTime;
  final Duration buildTime;
  LoadedDrawing(this.doc, this.scene, this.parseTime, this.buildTime);
}

class UnsupportedFormatException implements Exception {
  final String message;
  UnsupportedFormatException(this.message);
  @override
  String toString() => message;
}

CadFormat detectFormat(Uint8List bytes) {
  if (bytes.length >= 6) {
    final head = String.fromCharCodes(bytes.sublist(0, 6));
    if (RegExp(r'^AC\d{4}$').hasMatch(head)) return CadFormat.dwg;
  }
  // DXF: başta boşluklar ve "0" grup kodu, ardından SECTION
  final probe = String.fromCharCodes(bytes.sublist(0, bytes.length < 2048 ? bytes.length : 2048));
  if (probe.startsWith('AutoCAD Binary DXF')) return CadFormat.dxf;
  if (RegExp(r'^\s*(999\s*\r?\n[^\n]*\n\s*)?0\s*\r?\n\s*SECTION', multiLine: false).hasMatch(probe)) {
    return CadFormat.dxf;
  }
  if (probe.contains('SECTION') && probe.contains('HEADER')) return CadFormat.dxf;
  return CadFormat.unknown;
}

LoadedDrawing _loadSync(Uint8List bytes) {
  final format = detectFormat(bytes);
  switch (format) {
    case CadFormat.dwg:
      throw UnsupportedFormatException(
          'Bu bir DWG dosyası. CadGo\'nun kendi DWG okuyucusu geliştirme aşamasında; '
          'bir sonraki sürümde eklenecek. Şimdilik dosyayı DXF olarak kaydedip açabilirsiniz.');
    case CadFormat.unknown:
      throw UnsupportedFormatException('Dosya biçimi tanınmadı. DXF veya DWG dosyası seçin.');
    case CadFormat.dxf:
      break;
  }
  final sw = Stopwatch()..start();
  final doc = DxfReader.read(bytes);
  final parse = sw.elapsed;
  sw.reset();
  final scene = SceneBuilder.build(doc);
  return LoadedDrawing(doc, scene, parse, sw.elapsed);
}

/// Dosyayı arka planda (ayrı isolate'te) okur ve sahneyi hazırlar.
Future<LoadedDrawing> loadDrawing(Uint8List bytes) {
  if (kIsWeb) {
    return Future(() => _loadSync(bytes));
  }
  return compute(_loadSync, bytes);
}
