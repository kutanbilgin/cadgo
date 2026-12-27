import 'dart:typed_data';

import 'package:file_picker/file_picker.dart';
import 'package:material_ui/material_ui.dart';

import '../core/native/cad_engine.dart';
import '../services/project_store.dart';
import '../services/settings.dart';
import 'editor/editor_screen.dart';
import 'theme.dart';
import '../l10n/i18n.dart';

/// Dosya içe aktarma, yeni çizim ve proje açma akışları.
class ProjectActions {
  static Future<T?> _withProgress<T>(BuildContext context, String label, Future<T> Function() f) async {
    showDialog<void>(
      context: context,
      barrierDismissible: false,
      builder: (_) => PopScope(
        canPop: false,
        child: AlertDialog(
          content: Row(children: [
            const SizedBox(width: 24, height: 24, child: CircularProgressIndicator(strokeWidth: 2.5)),
            const SizedBox(width: 18),
            Expanded(child: Text(label)),
          ]),
        ),
      ),
    );
    try {
      return await f();
    } finally {
      if (context.mounted) Navigator.of(context, rootNavigator: true).pop();
    }
  }

  /// Cihazdan DWG/DXF seçip projelere ekler ve açar.
  static Future<void> importFile(BuildContext context) async {
    List<PlatformFile> files;
    try {
      files = await FilePicker.pickFiles(type: FileType.any);
    } catch (e) {
      if (context.mounted) showMessage(context, trf('Dosya seçilemedi: {0}', [e]), error: true);
      return;
    }
    if (files.isEmpty || !context.mounted) return;
    final f = files.first;
    final lower = f.name.toLowerCase();
    if (!lower.endsWith('.dxf') && !lower.endsWith('.dwg')) {
      showMessage(context, tr('Yalnızca DWG ve DXF dosyaları açılabilir.'), error: true);
      return;
    }
    Uint8List bytes;
    try {
      bytes = await f.readAsBytes();
    } catch (e) {
      if (context.mounted) showMessage(context, trf('Dosya okunamadı: {0}', [e]), error: true);
      return;
    }
    if (!context.mounted) return;
    final format = lower.endsWith('.dwg') ? 'dwg' : 'dxf';
    final name = f.name.substring(0, f.name.length - 4);
    try {
      final res = await _withProgress(context, trf('{0} açılıyor…', [f.name]), () async {
        final en = await CadEngine.open(bytes);
        final info = await en.run({'op': 'info'});
        final p = await ProjectStore.instance.create(
          name: name,
          format: format,
          bytes: bytes,
          entities: (info.data?['entities'] as num?)?.toInt() ?? 0,
          layers: (info.data?['layers'] as num?)?.toInt() ?? 0,
        );
        return (en, p);
      });
      if (res == null || !context.mounted) return;
      await _push(context, res.$1, res.$2);
    } on CadException catch (e) {
      if (context.mounted) _error(context, f.name, e.message);
    }
  }

  static void _error(BuildContext context, String title, String msg) {
    showDialog<void>(
      context: context,
      builder: (c) => AlertDialog(
        icon: const Icon(Icons.error_outline, color: CG.danger, size: 36),
        title: Text(title, overflow: TextOverflow.ellipsis),
        content: Text(msg),
        actions: [FilledButton(onPressed: () => Navigator.pop(c), child: Text(tr('Tamam')))],
      ),
    );
  }

  /// Yeni boş çizim oluşturur.
  static Future<void> newDrawing(BuildContext context, {Tool tool = Tool.line}) async {
    final c = TextEditingController(text: tr('Yeni çizim'));
    c.selection = TextSelection(baseOffset: 0, extentOffset: c.text.length);
    final name = await showDialog<String>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(tr('Yeni çizim')),
        content: Column(mainAxisSize: MainAxisSize.min, crossAxisAlignment: CrossAxisAlignment.start, children: [
          TextField(controller: c, autofocus: true, decoration: InputDecoration(labelText: tr('Çizim adı'))),
          const SizedBox(height: 10),
          Text(trf('Birim: {0} ({1})', [AppSettings.instance.unit.name, AppSettings.instance.unit.symbol]),
              style: const TextStyle(color: CG.textDim, fontSize: 13)),
        ]),
        actions: [
          TextButton(onPressed: () => Navigator.pop(ctx), child: Text(tr('İptal'))),
          FilledButton(onPressed: () => Navigator.pop(ctx, c.text), child: Text(tr('Oluştur'))),
        ],
      ),
    );
    if (name == null || !context.mounted) return;
    final en = CadEngine.create();
    await en.run({'op': 'set_units', 'units': AppSettings.instance.unitCode});
    final (data, _) = await en.saveDxf();
    final p = await ProjectStore.instance.create(name: name.trim().isEmpty ? tr('Yeni çizim') : name, format: 'dxf', bytes: data, layers: 1);
    if (!context.mounted) return;
    await _push(context, en, p, tool: tool);
  }

  /// Kayıtlı projeyi açar.
  static Future<void> open(BuildContext context, Project p, {Tool tool = Tool.select}) async {
    final store = ProjectStore.instance;
    try {
      final res = await _withProgress(context, trf('{0} açılıyor…', [p.fileName]), () async {
        final bytes = await store.fileOf(p).readAsBytes();
        return CadEngine.open(bytes);
      });
      if (res == null || !context.mounted) return;
      await store.touch(p);
      if (!context.mounted) return;
      await _push(context, res, p, tool: tool);
    } on CadException catch (e) {
      if (context.mounted) _error(context, p.fileName, e.message);
    } catch (e) {
      if (context.mounted) _error(context, p.fileName, trf('Dosya açılamadı: {0}', [e]));
    }
  }

  static Future<void> _push(BuildContext context, CadEngine en, Project p, {Tool tool = Tool.select}) {
    return Navigator.of(context).push(MaterialPageRoute<void>(
      builder: (_) => EditorScreen(engine: en, project: p, initialTool: tool),
    ));
  }

  /// Örnek çizimi projelere ekler.
  static Future<void> openSample(BuildContext context, Uint8List bytes) async {
    try {
      final en = await CadEngine.open(bytes);
      final info = await en.run({'op': 'info'});
      final p = await ProjectStore.instance.create(
        name: tr('Örnek plan'),
        format: 'dxf',
        bytes: bytes,
        entities: (info.data?['entities'] as num?)?.toInt() ?? 0,
        layers: (info.data?['layers'] as num?)?.toInt() ?? 0,
      );
      if (!context.mounted) return;
      await _push(context, en, p);
    } on CadException catch (e) {
      if (context.mounted) _error(context, tr('Örnek plan'), e.message);
    }
  }
}
