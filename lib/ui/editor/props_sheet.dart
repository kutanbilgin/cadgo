import 'package:material_ui/material_ui.dart';

import '../../core/native/cad_engine.dart';
import '../../services/pro.dart';
import '../pro_sheet.dart';
import '../theme.dart';
import '../../l10n/i18n.dart';

/// Seçili nesnenin özellikleri: tür, katman, ölçü ve konum.
Future<void> showPropsSheet(BuildContext context, {required CadEngine engine, required VoidCallback onChanged}) {
  return showModalBottomSheet<void>(
    context: context,
    isScrollControlled: true,
    builder: (_) => _PropsSheet(engine: engine, onChanged: onChanged),
  );
}

class _PropsSheet extends StatefulWidget {
  final CadEngine engine;
  final VoidCallback onChanged;
  const _PropsSheet({required this.engine, required this.onChanged});

  @override
  State<_PropsSheet> createState() => _PropsSheetState();
}

class _PropsSheetState extends State<_PropsSheet> {
  Map<String, dynamic>? _p;

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final r = await widget.engine.run({'op': 'props'});
    if (!mounted) return;
    setState(() => _p = r.ok ? (r.data as Map).cast<String, dynamic>() : {'error': r.error});
  }

  bool _pro() {
    if (ProService.instance.has(ProFeature.editProps)) return true;
    showProSheet(context, feature: ProFeature.editProps);
    return false;
  }

  Future<void> _set(String key, dynamic value, {bool many = false}) async {
    final p = _p!;
    final r = await widget.engine.run(many
        ? {'op': 'set_prop_many', 'key': key, 'value': value}
        : {'op': 'set_prop', 'id': p['id'], 'key': key, 'value': value});
    if (!mounted) return;
    if (!r.ok) {
      showMessage(context, r.error ?? tr('Değiştirilemedi'), error: true);
    }
    widget.onChanged();
    await _load();
  }

  String _fmt(Map<String, dynamic> f) {
    final v = f['value'];
    switch (f['kind']) {
      case 'number':
        return fmtNum((v as num).toDouble(), 3);
      case 'angle':
        return trf('{0}°', [fmtNum((v as num).toDouble(), 2)]);
      case 'bool':
        return v == true ? tr('Evet') : tr('Hayır');
      default:
        return '$v';
    }
  }

  Future<void> _edit(Map<String, dynamic> f) async {
    if (!_pro()) return;
    final kind = f['kind'] as String;
    if (kind == 'bool') {
      await _set(f['key'] as String, !(f['value'] as bool));
      return;
    }
    final isText = kind == 'text' || kind == 'multiline' || kind == 'string';
    final c = TextEditingController(
        text: isText ? '${f['value']}' : fmtPlain((f['value'] as num).toDouble(), kind == 'int' ? 0 : 4));
    final v = await showDialog<String>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(f['label'] as String),
        content: TextField(
          controller: c,
          autofocus: true,
          minLines: 1,
          maxLines: kind == 'multiline' ? 6 : 1,
          keyboardType: isText ? TextInputType.text : const TextInputType.numberWithOptions(decimal: true, signed: true),
          decoration: InputDecoration(suffixText: kind == 'angle' ? '°' : null),
        ),
        actions: [
          TextButton(onPressed: () => Navigator.pop(ctx), child: Text(tr('İptal'))),
          FilledButton(onPressed: () => Navigator.pop(ctx, c.text), child: Text(tr('Uygula'))),
        ],
      ),
    );
    if (v == null) return;
    if (isText) {
      await _set(f['key'] as String, v);
      return;
    }
    final n = parseNum(v);
    if (n == null) {
      if (mounted) showMessage(context, tr('Geçerli bir sayı girin.'), error: true);
      return;
    }
    await _set(f['key'] as String, n);
  }

  Future<void> _changeLayer({bool many = false}) async {
    if (!_pro()) return;
    final r = await widget.engine.run({'op': 'layers'});
    if (!mounted || !r.ok) return;
    final names = [for (final l in r.data as List) (l as Map)['name'] as String];
    final pick = await showDialog<String>(
      context: context,
      builder: (ctx) => SimpleDialog(
        title: Text(tr('Katman seç')),
        children: [
          for (final n in names)
            SimpleDialogOption(onPressed: () => Navigator.pop(ctx, n), child: Text(n)),
        ],
      ),
    );
    if (pick != null) await _set('layer', pick, many: many);
  }

  @override
  Widget build(BuildContext context) {
    final p = _p;
    return DraggableScrollableSheet(
      expand: false,
      initialChildSize: 0.6,
      maxChildSize: 0.95,
      builder: (context, sc) {
        if (p == null) return const Center(child: CircularProgressIndicator());
        if (p['error'] != null) return Center(child: Text('${p['error']}'));
        if (p['multiple'] != null) {
          final types = (p['types'] as Map).cast<String, dynamic>();
          return ListView(controller: sc, padding: const EdgeInsets.fromLTRB(20, 0, 20, 24), children: [
            Text(trf('{0} nesne seçili', [p['multiple']]), style: const TextStyle(fontSize: 20, fontWeight: FontWeight.w700)),
            const SizedBox(height: 12),
            for (final e in types.entries) _row(e.key, '${e.value}', null),
            const SizedBox(height: 16),
            OutlinedButton.icon(
              onPressed: () => _changeLayer(many: true),
              icon: const Icon(Icons.layers_outlined),
              label: Text(tr('Katmanı değiştir')),
            ),
          ]);
        }
        final fields = [for (final f in p['fields'] as List) (f as Map).cast<String, dynamic>()];
        final canEdit = ProService.instance.has(ProFeature.editProps);
        return ListView(controller: sc, padding: const EdgeInsets.fromLTRB(20, 0, 20, 24), children: [
          Row(children: [
            Text('${p['name']}', style: const TextStyle(fontSize: 20, fontWeight: FontWeight.w700)),
            const SizedBox(width: 8),
            Text('${p['type']}', style: const TextStyle(color: CG.textDim, fontSize: 12)),
            const Spacer(),
            if (!canEdit) const ProBadge(),
          ]),
          const SizedBox(height: 12),
          _row(tr('Katman'), '${p['layer']}', () => _changeLayer()),
          _row(tr('Renk'), '${p['color']}', null),
          _row(tr('Çizgi tipi'), '${p['linetype']}' == 'ByLayer' ? tr('Katmana göre') : '${p['linetype']}', null),
          const Divider(height: 24),
          for (final f in fields)
            _row(f['label'] as String, _fmt(f), f['editable'] == true ? () => _edit(f) : null),
        ]);
      },
    );
  }

  Widget _row(String k, String v, VoidCallback? onEdit) => InkWell(
        onTap: onEdit,
        borderRadius: BorderRadius.circular(8),
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: 10, horizontal: 4),
          child: Row(children: [
            Expanded(child: Text(k, style: const TextStyle(color: CG.textDim))),
            Flexible(
              flex: 2,
              child: Text(v,
                  textAlign: TextAlign.right,
                  maxLines: 3,
                  overflow: TextOverflow.ellipsis,
                  style: const TextStyle(fontWeight: FontWeight.w600)),
            ),
            SizedBox(
              width: 28,
              child: onEdit == null ? null : const Icon(Icons.edit_outlined, size: 16, color: CG.cyan),
            ),
          ]),
        ),
      );
}
