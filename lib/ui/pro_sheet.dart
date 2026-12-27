import 'package:material_ui/material_ui.dart';

import '../services/pro.dart';
import 'theme.dart';
import '../l10n/i18n.dart';

/// Pro abonelik paneli.
Future<void> showProSheet(BuildContext context, {ProFeature? feature}) {
  return showModalBottomSheet<void>(
    context: context,
    isScrollControlled: true,
    builder: (_) => ProSheet(feature: feature),
  );
}

class ProSheet extends StatefulWidget {
  final ProFeature? feature;
  const ProSheet({super.key, this.feature});

  @override
  State<ProSheet> createState() => _ProSheetState();
}

class _ProSheetState extends State<ProSheet> {
  final _pro = ProService.instance;
  String _plan = ProService.yearlyId;

  @override
  void initState() {
    super.initState();
    _pro.addListener(_on);
  }

  @override
  void dispose() {
    _pro.removeListener(_on);
    super.dispose();
  }

  void _on() {
    if (!mounted) return;
    setState(() {});
    if (_pro.isPro) {
      Navigator.of(context).maybePop();
      showMessage(context, tr('CADGo Pro etkin. Teşekkürler!'));
    }
  }

  Future<void> _buy() async {
    final err = await _pro.buy(_plan);
    if (err != null && mounted) showMessage(context, err, error: true);
  }

  @override
  Widget build(BuildContext context) {
    return DraggableScrollableSheet(
      expand: false,
      initialChildSize: 0.82,
      maxChildSize: 0.95,
      builder: (context, sc) => ListView(
        controller: sc,
        padding: const EdgeInsets.fromLTRB(20, 0, 20, 28),
        children: [
          Row(children: [
            const Icon(Icons.workspace_premium, color: CG.cyan, size: 30),
            const SizedBox(width: 10),
            const Text('CADGo Pro', style: TextStyle(fontSize: 24, fontWeight: FontWeight.w800)),
          ]),
          if (widget.feature != null) ...[
            const SizedBox(height: 10),
            Text(trf('"{0}" Pro üyelikle kullanılabilir.', [widget.feature!.label]),
                style: const TextStyle(color: CG.textDim, fontSize: 15)),
          ],
          const SizedBox(height: 18),
          for (final f in ProFeature.values)
            Padding(
              padding: const EdgeInsets.symmetric(vertical: 5),
              child: Row(children: [
                const Icon(Icons.check_circle, color: CG.cyan, size: 20),
                const SizedBox(width: 12),
                Expanded(child: Text(f.label, style: const TextStyle(fontSize: 15))),
              ]),
            ),
          const SizedBox(height: 18),
          PlanOptions(selected: _plan, onChanged: (v) => setState(() => _plan = v)),
          const SizedBox(height: 16),
          FilledButton(
            onPressed: _pro.loading ? null : _buy,
            child: _pro.loading
                ? const SizedBox(width: 22, height: 22, child: CircularProgressIndicator(strokeWidth: 2))
                : const Text("Pro'ya Geç"),
          ),
          if (_pro.storeError != null) ...[
            const SizedBox(height: 10),
            Text(_pro.storeError!, textAlign: TextAlign.center, style: const TextStyle(color: CG.warning, fontSize: 13)),
          ],
          const SizedBox(height: 8),
          TextButton(
            onPressed: () async {
              final e = await _pro.restore();
              if (e != null && context.mounted) showMessage(context, e, error: true);
            },
            child: Text(tr('Satın alımları geri yükle')),
          ),
          const SizedBox(height: 6),
          Text(
            tr('Abonelik, mağaza hesabınız üzerinden yönetilir ve iptal edilmedikçe dönem sonunda otomatik yenilenir. İptal, mağaza abonelik ayarlarından yapılır. Ücretsiz sürümde görüntüleme, temel çizim ve düzenleme, ölçüm, ölçülendirme ve cihaza kaydetme her zaman kullanılabilir.'),
            style: const TextStyle(color: CG.textDim, fontSize: 12, height: 1.4),
          ),
        ],
      ),
    );
  }
}

/// Aylık / yıllık plan seçenekleri (Ayarlar ekranında da kullanılır).
class PlanOptions extends StatelessWidget {
  final String selected;
  final ValueChanged<String> onChanged;
  const PlanOptions({super.key, required this.selected, required this.onChanged});

  @override
  Widget build(BuildContext context) {
    final pro = ProService.instance;
    return Row(children: [
      Expanded(
        child: _PlanCard(
          title: tr('Aylık'),
          price: pro.priceOf(ProService.monthlyId),
          period: '/ay',
          selected: selected == ProService.monthlyId,
          onTap: () => onChanged(ProService.monthlyId),
        ),
      ),
      const SizedBox(width: 12),
      Expanded(
        child: _PlanCard(
          title: tr('Yıllık'),
          price: pro.priceOf(ProService.yearlyId),
          period: tr('/yıl'),
          badge: tr('%17 tasarruf'),
          selected: selected == ProService.yearlyId,
          onTap: () => onChanged(ProService.yearlyId),
        ),
      ),
    ]);
  }
}

class _PlanCard extends StatelessWidget {
  final String title, price, period;
  final String? badge;
  final bool selected;
  final VoidCallback onTap;
  const _PlanCard(
      {required this.title, required this.price, required this.period, this.badge, required this.selected, required this.onTap});

  @override
  Widget build(BuildContext context) {
    return InkWell(
      onTap: onTap,
      borderRadius: BorderRadius.circular(14),
      child: Container(
        padding: const EdgeInsets.all(14),
        decoration: BoxDecoration(
          color: selected ? CG.cyan.withValues(alpha: 0.10) : CG.card,
          borderRadius: BorderRadius.circular(14),
          border: Border.all(color: selected ? CG.cyan : CG.border, width: selected ? 1.6 : 1),
        ),
        child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
          Row(children: [
            Text(title, style: const TextStyle(fontWeight: FontWeight.w700, fontSize: 15)),
            const Spacer(),
            Icon(selected ? Icons.radio_button_checked : Icons.radio_button_off,
                color: selected ? CG.cyan : CG.textDim, size: 20),
          ]),
          const SizedBox(height: 8),
          Text.rich(TextSpan(children: [
            TextSpan(text: price, style: const TextStyle(fontSize: 20, fontWeight: FontWeight.w800)),
            TextSpan(text: period, style: const TextStyle(color: CG.textDim)),
          ])),
          const SizedBox(height: 6),
          if (badge != null)
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
              decoration: BoxDecoration(color: CG.cyan.withValues(alpha: 0.18), borderRadius: BorderRadius.circular(6)),
              child: Text(badge!, style: const TextStyle(color: CG.cyan, fontSize: 11, fontWeight: FontWeight.w700)),
            )
          else
            const SizedBox(height: 20),
        ]),
      ),
    );
  }
}
