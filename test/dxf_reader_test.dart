import 'dart:io';
import 'dart:typed_data';

import 'package:cadgo/core/geometry/curves.dart';
import 'package:cadgo/core/geometry/geometry.dart';
import 'package:cadgo/core/io/dxf/dxf_reader.dart';
import 'package:cadgo/core/io/text_decoding.dart';
import 'package:cadgo/core/model/colors.dart';
import 'package:cadgo/core/model/entities.dart';
import 'package:cadgo/core/scene/mtext.dart';
import 'package:cadgo/core/scene/scene_builder.dart';
import 'package:flutter_test/flutter_test.dart';

Uint8List _dxf(List<Object> pairs) {
  final sb = StringBuffer();
  for (final p in pairs) {
    sb.writeln(p);
  }
  return Uint8List.fromList(sb.toString().codeUnits);
}

void main() {
  group('DXF okuyucu', () {
    test('örnek planı okur ve sahne üretir (R2010, UTF-8)', () {
      final bytes = File('assets/samples/ornek_plan.dxf').readAsBytesSync();
      final doc = DxfReader.read(bytes);
      expect(doc.version, 'AC1024');
      expect(doc.layers.containsKey('DUVAR'), isTrue);
      expect(doc.blocks.containsKey('KAPI_90'), isTrue);
      final stats = doc.entityStats();
      expect(stats['INSERT'], greaterThan(3));
      expect(stats['HATCH'], 2);
      expect(stats['DIMENSION'], 4);
      final texts = doc.entities.whereType<TextEntity>().map((e) => e.text).toList();
      expect(texts, contains('Çalışma Köşesi — ğüşiöç İĞÜŞÖÇ'));

      final scene = SceneBuilder.build(doc);
      expect(scene.lines, isNotEmpty);
      expect(scene.texts.length, greaterThan(8));
      expect(scene.fills, isNotEmpty);
      expect(scene.extents.minX, lessThan(0));
      expect(scene.extents.maxX, greaterThan(12000));
    });

    test('R2000 dosyasında \\U+ kaçışlı Türkçe karakterler', () {
      final bytes = File('test/fixtures/plan_r2000.dxf').readAsBytesSync();
      final doc = DxfReader.read(bytes);
      expect(doc.version, 'AC1015');
      final texts = doc.entities.whereType<TextEntity>().map((e) => e.text).toList();
      expect(texts, contains('Çalışma Köşesi — ğüşiöç İĞÜŞÖÇ'));
      final scene = SceneBuilder.build(doc);
      expect(scene.texts, isNotEmpty);
    });

    test('ANSI_1254 kod sayfası baytları', () {
      final head = '0\nSECTION\n2\nHEADER\n9\n\$DWGCODEPAGE\n3\nANSI_1254\n0\nENDSEC\n'
          '0\nSECTION\n2\nENTITIES\n0\nTEXT\n8\n0\n10\n0\n20\n0\n40\n1\n1\n';
      final tail = '\n0\nENDSEC\n0\nEOF\n';
      final bytes = Uint8List.fromList([
        ...head.codeUnits,
        0xC7, 0x61, 0x6C, 0xFD, 0xFE, 0x6D, 0x61, 0x20, 0xDD, 0xD0, 0xDE, // Çalışma İĞŞ
        ...tail.codeUnits,
      ]);
      final doc = DxfReader.read(bytes);
      expect(doc.codepage, 'ANSI_1254');
      expect((doc.entities.single as TextEntity).text, 'Çalışma İĞŞ');
    });

    test('LWPOLYLINE bulge ve renkler', () {
      final doc = DxfReader.read(_dxf([
        0, 'SECTION', 2, 'ENTITIES', //
        0, 'LWPOLYLINE', 8, 'A', 62, 1, 90, 2, 70, 0,
        10, 0, 20, 0, 42, 1, 10, 10, 20, 0,
        0, 'LINE', 8, 'A', 10, 0, 20, 0, 11, 5, 21, 5,
        0, 'ENDSEC', 0, 'EOF',
      ]));
      final pl = doc.entities.first as PolylineEntity;
      expect(pl.vertices.length, 2);
      expect(pl.vertices[0].bulge, 1);
      expect(pl.aci, 1);
      final scene = SceneBuilder.build(doc);
      // bulge=1: saat yönü tersine yarım daire, kirişin sağ tarafına (aşağı) çıkar
      expect(scene.extents.minY, closeTo(-5, 0.01));
      expect(scene.lines.any((b) => b.color == aciToArgb(1)), isTrue);
    });
  });

  group('Geometri', () {
    test('ACI tablosu', () {
      expect(aciToArgb(1), 0xFFFF0000);
      expect(aciToArgb(10), 0xFFFF0000);
      expect(aciToArgb(11), 0xFFFF7F7F);
      expect(aciToArgb(12), 0xFFA50000);
      expect(aciToArgb(250), 0xFF333333);
      expect(aciToArgb(7), kForeground);
    });

    test('OCS ters ekstrüzyon x eksenini aynalar', () {
      final m = Mat2D.ocs(const Vec3(0, 0, -1));
      final p = m.apply(const Vec2(3, 4));
      expect(p.x, closeTo(-3, 1e-9));
      expect(p.y, closeTo(4, 1e-9));
    });

    test('NURBS uç noktalardan geçer', () {
      final pts = nurbsPoints(3, [0, 0, 0, 0, 1, 1, 1, 1],
          const [Vec2(0, 0), Vec2(1, 2), Vec2(3, 2), Vec2(4, 0)], const [], 0.01, 0);
      expect(pts.first.x, closeTo(0, 1e-9));
      expect(pts.last.x, closeTo(4, 1e-9));
    });
  });

  group('Metin', () {
    test('MTEXT biçim kodları temizlenir', () {
      expect(mtextToPlain(r'{\fArial|b1;Kalın}\PSatır 2 \S1/2;'), 'Kalın\nSatır 2 1/2');
      expect(mtextToPlain(r'\C1;Kırmızı\~metin'), 'Kırmızı\u00A0metin');
    });
    test('özel kodlar', () {
      expect(decodeCadEscapes('%%c50 %%d %%p0.1'), 'Ø50 ° ±0.1');
      expect(decodeCadEscapes(r'\U+011Fa'), 'ğa');
    });
    test('cp1254', () {
      expect(decodeAnsi([0xD0, 0xDD, 0xDE, 0xF0, 0xFD, 0xFE], 'ANSI_1254'), 'ĞİŞğış');
    });
  });
}
