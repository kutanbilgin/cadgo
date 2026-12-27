import 'dart:io';
import 'dart:typed_data';

import 'package:cadgo/core/native/cad_engine.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  Uint8List sample() => File('assets/samples/ornek_plan.dxf').readAsBytesSync();

  test('örnek DXF açılır ve sahne üretilir', () async {
    final en = await CadEngine.open(sample());
    final scene = await en.scene();
    expect(scene.layers, isNotEmpty);
    expect(scene.lines, isNotEmpty);
    expect(scene.texts.any((t) => t.text == 'SALON'), isTrue);
    final info = await en.run({'op': 'info'});
    expect(info.ok, isTrue);
    expect(info.data['entities'], greaterThan(10));
    await en.dispose();
  });

  test('bozuk DWG dürüstçe bildirilir', () async {
    final bytes = Uint8List.fromList('AC1032'.codeUnits + List.filled(64, 0));
    await expectLater(
      CadEngine.open(bytes),
      throwsA(isA<CadException>().having((e) => e.message, 'mesaj', contains('DWG'))),
    );
  });

  test('çiz, düzenle, geri al, kaydet, yeniden aç', () async {
    final en = CadEngine.create();
    var r = await en.run({
      'op': 'rect',
      'a': [0, 0],
      'b': [100, 50]
    });
    expect(r.ok, isTrue);
    final id = r.data as int;
    r = await en.run({
      'op': 'move',
      'ids': [id],
      'd': [10, 10]
    });
    expect(r.ok, isTrue);
    expect(r.canUndo, isTrue);
    r = await en.run({
      'op': 'circle',
      'c': [0, 0],
      'r': 0
    });
    expect(r.ok, isFalse);
    expect(r.error, contains('Yarıçap'));
    r = await en.run({'op': 'pick', 'p': [110, 35], 'tol': 1.0});
    expect(r.data, id);
    expect(r.selection, [id]);
    final sel = await en.selectionSegments();
    expect(sel.length, 16);
    final (data, warnings) = await en.saveDxf();
    expect(warnings, isEmpty);
    final en2 = await CadEngine.open(data);
    final info = await en2.run({'op': 'info'});
    expect(info.data['entities'], 1);
    await en.dispose();
    await en2.dispose();
  });

  test('3B tel kafes', () async {
    final en = await CadEngine.open(sample());
    final w = await en.wire();
    expect(w.count, greaterThan(0));
    await en.dispose();
  });

  test('gerçek DWG açılır, çizilir ve DXF olarak kaydedilir', () async {
    final f = File('rust/target/dwg-samples/example_2018.dwg');
    if (!f.existsSync()) {
      markTestSkipped('DWG örnekleri yok (tool/fetch_dwg_samples.sh)');
      return;
    }
    final en = await CadEngine.open(f.readAsBytesSync());
    final info = await en.run({'op': 'info'});
    expect(info.data['source'], 'dwg');
    expect(info.data['entities'], 66);
    final scene = await en.scene();
    expect(scene.lines, isNotEmpty);
    expect(scene.texts, isNotEmpty);
    final (dxf, _) = await en.saveDxf();
    await en.dispose();
    final again = await CadEngine.open(dxf);
    final info2 = await again.run({'op': 'info'});
    expect(info2.data['entities'], greaterThan(50));
    await again.dispose();
  });
}
