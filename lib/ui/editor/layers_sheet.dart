import 'package:material_ui/material_ui.dart';

import '../../core/model/colors.dart';
import '../../core/native/cad_engine.dart';
import '../../services/pro.dart';
import '../pro_sheet.dart';
import '../theme.dart';
import '../../l10n/i18n.dart';

/// Katman listesi: görünürlük, kilit, geçerli katman, renk, yeni katman.
Future<void> showLayersSheet(BuildContext context, {required CadEngine engine, required VoidCallback onChanged}) {
  return showModalBottomSheet<void>(
    context: context,
    isScrollControlled: true,
    builder: (_) => _LayersSheet(engine: engine, onChanged: onChanged),
  );
}

class _LayersSheet extends StatefulWidget {
  final CadEngine engine;
  final VoidCallback onChanged;
  const _LayersSheet({required this.engine, required this.onChanged});

  @override
  State<_LayersSheet> createState() => _LayersSheetState();
}

class _LayersSheetState extends State<_LayersSheet> {
  List<Map<String, dynamic>> _layers = [];
  String _filter = '';

  @override
  void initState() {
    super.initState();
    _load();
  }

  Future<void> _load() async {
    final r = await widget.engine.run({'op': 'layers'});
    if (!mounted || !r.ok) return;
    setState(() => _layers = [for (final l in r.data as List) (l as Map).cast<String, dynamic>()]);
  }

  Future<void> _run(Map<String, dynamic> c) async {
    final r = await widget.engine.run(c);
    if (!mounted) return;
    if (!r.ok) showMessage(context, r.error ?? tr('İşlem başarısız'), error: true);
    await _load();
    widget.onChanged();
  }

  bool _pro() {
    if (ProService.instance.has(ProFeature.layerManage)) return true;
    showProSheet(context, feature: ProFeature.layerManage);
    return false;
  }

  Future<void> _addLayer() async {
    if (!_pro()) return;
    final c = TextEditingController();
    final name = await showDialog<String>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(tr('Yeni katman')),
        content: TextField(controller: c, autofocus: true, decoration: InputDecoration(hintText: tr('Katman adı'))),
        actions: [
          TextButton(onPressed: () => Navigator.pop(ctx), child: Text(tr('İptal'))),
          FilledButton(onPressed: () => Navigator.pop(ctx, c.text), child: Text(tr('Ekle'))),
        ],
      ),
    );
    if (name == null) return;
    await _run({'op': 'add_layer', 'name': name, 'aci': 7});
    await _run({'op': 'current_layer', 'name': name.trim()});
  }

  Future<void> _pickColor(Map<String, dynamic> l) async {
    if (!_pro()) return;
    const choices = [1, 2, 3, 4, 5, 6, 7, 8, 9, 30, 40, 140, 200, 250, 253];
    final aci = await showDialog<int>(
      context: context,
      builder: (ctx) => AlertDialog(
        title: Text(trf('{0} · renk', [l['name']])),
        content: Wrap(spacing: 10, runSpacing: 10, children: [
          for (final a in choices)
            InkWell(
              onTap: () => Navigator.pop(ctx, a),
              customBorder: const CircleBorder(),
              child: Container(
                width: 40,
                height: 40,
                decoration: BoxDecoration(
                  color: Color(resolveForeground(aciToArgb(a), true)),
                  shape: BoxShape.circle,
                  border: Border.all(color: l['aci'] == a ? CG.cyan : CG.border, width: l['aci'] == a ? 3 : 1),
                ),
                alignment: Alignment.center,
                child: Text('$a', style: const TextStyle(fontSize: 10, color: Colors.black54)),
              ),
            ),
        ]),
      ),
    );
    if (aci != null) await _run({'op': 'layer_color', 'name': l['name'], 'aci': aci});
  }

  @override
  Widget build(BuildContext context) {
    final list = _filter.isEmpty
        ? _layers
        : _layers.where((l) => (l['name'] as String).toLowerCase().contains(_filter.toLowerCase())).toList();
    return DraggableScrollableSheet(
      expand: false,
      initialChildSize: 0.65,
      maxChildSize: 0.95,
      builder: (context, sc) => Column(children: [
        Padding(
          padding: const EdgeInsets.fromLTRB(20, 0, 12, 8),
          child: Row(children: [
            Text(tr('Katmanlar'), style: TextStyle(fontSize: 20, fontWeight: FontWeight.w700)),
            const SizedBox(width: 8),
            Text('${_layers.length}', style: const TextStyle(color: CG.textDim)),
            const Spacer(),
            TextButton.icon(
              onPressed: () => _run({'op': 'all_layers_on', 'on': true}),
              icon: const Icon(Icons.visibility_outlined, size: 18),
              label: Text(tr('Tümü')),
            ),
            IconButton(onPressed: _addLayer, icon: const Icon(Icons.add_circle_outline, color: CG.cyan)),
          ]),
        ),
        if (_layers.length > 8)
          Padding(
            padding: const EdgeInsets.fromLTRB(16, 0, 16, 8),
            child: TextField(
              decoration: InputDecoration(
                  hintText: tr('Katman ara'), prefixIcon: Icon(Icons.search), isDense: true),
              onChanged: (v) => setState(() => _filter = v),
            ),
          ),
        Expanded(
          child: ListView.separated(
            controller: sc,
            itemCount: list.length,
            separatorBuilder: (_, _) => const Divider(indent: 64),
            itemBuilder: (context, i) {
              final l = list[i];
              final on = l['on'] == true;
              final locked = l['locked'] == true;
              final current = l['current'] == true;
              final frozen = l['frozen'] == true;
              return ListTile(
                onTap: () => _run({'op': 'current_layer', 'name': l['name']}),
                leading: GestureDetector(
                  onTap: () => _pickColor(l),
                  child: Container(
                    width: 28,
                    height: 28,
                    decoration: BoxDecoration(
                      color: Color(resolveForeground((l['argb'] as num).toInt(), true)),
                      borderRadius: BorderRadius.circular(8),
                      border: Border.all(color: current ? CG.cyan : CG.border, width: current ? 2 : 1),
                    ),
                  ),
                ),
                title: Row(children: [
                  Flexible(
                    child: Text(l['name'] as String,
                        overflow: TextOverflow.ellipsis,
                        style: TextStyle(
                            fontWeight: current ? FontWeight.w700 : FontWeight.w500,
                            color: on ? CG.text : CG.textDim)),
                  ),
                  if (current) ...[
                    const SizedBox(width: 8),
                    Container(
                      padding: const EdgeInsets.symmetric(horizontal: 6, vertical: 2),
                      decoration: BoxDecoration(
                          color: CG.cyan.withValues(alpha: 0.15), borderRadius: BorderRadius.circular(6)),
                      child: Text(tr('Geçerli'), style: TextStyle(fontSize: 10, color: CG.cyan)),
                    ),
                  ],
                ]),
                subtitle: Text(
                    trf('{0} nesne', [l['count']]) + (frozen ? tr(' · dondurulmuş') : '') + (locked ? tr(' · kilitli') : ''),
                    style: const TextStyle(color: CG.textDim, fontSize: 12)),
                trailing: Row(mainAxisSize: MainAxisSize.min, children: [
                  IconButton(
                    tooltip: on ? tr('Gizle') : tr('Göster'),
                    onPressed: () => _run({'op': 'layer_flags', 'name': l['name'], 'on': !on}),
                    icon: Icon(on ? Icons.visibility_outlined : Icons.visibility_off_outlined,
                        color: on ? CG.text : CG.textDim),
                  ),
                  IconButton(
                    tooltip: locked ? tr('Kilidi aç') : tr('Kilitle'),
                    onPressed: () {
                      if (_pro()) _run({'op': 'layer_flags', 'name': l['name'], 'locked': !locked});
                    },
                    icon: Icon(locked ? Icons.lock_outline : Icons.lock_open_outlined,
                        color: locked ? CG.warning : CG.textDim),
                  ),
                ]),
              );
            },
          ),
        ),
      ]),
    );
  }
}
