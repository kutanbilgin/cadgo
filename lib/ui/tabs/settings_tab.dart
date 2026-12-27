import 'package:flutter/foundation.dart';
import 'package:material_ui/material_ui.dart';

import '../../core/native/cad_engine.dart';
import '../../services/pro.dart';
import '../../services/project_store.dart';
import '../../services/settings.dart';
import '../legal_screen.dart';
import '../pro_sheet.dart';
import '../theme.dart';
import '../../l10n/i18n.dart';

class SettingsTab extends StatefulWidget {
  const SettingsTab({super.key});

  @override
  State<SettingsTab> createState() => _SettingsTabState();
}

class _SettingsTabState extends State<SettingsTab> {
  final _s = AppSettings.instance;
  final _pro = ProService.instance;
  final _store = ProjectStore.instance;
  String _plan = ProService.yearlyId;
  int _used = 0;
  int _count = 0;

  @override
  void initState() {
    super.initState();
    _store.addListener(_loadStorage);
    _loadStorage();
  }

  @override
  void dispose() {
    _store.removeListener(_loadStorage);
    super.dispose();
  }

  Future<void> _loadStorage() async {
    final u = await _store.totalSize();
    final c = await _store.count();
    if (mounted) {
      setState(() {
        _used = u;
        _count = c;
      });
    }
  }

  Future<void> _buy() async {
    final err = await _pro.buy(_plan);
    if (err != null && mounted) showMessage(context, err, error: true);
  }

  Future<void> _pickLanguage() async {
    final v = await showModalBottomSheet<String>(
      context: context,
      builder: (c) => SafeArea(
        child: SingleChildScrollView(
          child: Column(mainAxisSize: MainAxisSize.min, children: [
            Padding(
              padding: const EdgeInsets.only(top: 16, bottom: 4),
              child: Text(tr('Dil'), style: const TextStyle(fontSize: 18, fontWeight: FontWeight.w700)),
            ),
            ListTile(
              title: Text(tr('Cihaz dili')),
              subtitle: Text(langNames[I18n.systemLang()]!),
              trailing: _s.language.isEmpty ? const Icon(Icons.check, color: CG.cyan) : null,
              onTap: () => Navigator.pop(c, ''),
            ),
            for (final code in supportedLangs)
              ListTile(
                title: Text(langNames[code]!),
                trailing: _s.language == code ? const Icon(Icons.check, color: CG.cyan) : null,
                onTap: () => Navigator.pop(c, code),
              ),
          ]),
        ),
      ),
    );
    if (v != null) _s.setLanguage(v);
  }

  Future<void> _pickUnit() async {
    final u = await showModalBottomSheet<int>(
      context: context,
      builder: (c) => SafeArea(
        child: Column(mainAxisSize: MainAxisSize.min, children: [
          Padding(
            padding: EdgeInsets.only(bottom: 4),
            child: Text(tr('Ölçü birimi'), style: TextStyle(fontSize: 18, fontWeight: FontWeight.w700)),
          ),
          Padding(
            padding: EdgeInsets.symmetric(horizontal: 24, vertical: 4),
            child: Text(tr('Yeni çizimlerde kullanılır. Açılan dosyalar kendi birimini korur.'),
                textAlign: TextAlign.center, style: TextStyle(color: CG.textDim, fontSize: 13)),
          ),
          for (final unit in DrawingUnit.all)
            ListTile(
              title: Text(trf('{0} ({1})', [unit.name, unit.symbol])),
              trailing: unit.code == _s.unitCode ? const Icon(Icons.check, color: CG.cyan) : null,
              onTap: () => Navigator.pop(c, unit.code),
            ),
        ]),
      ),
    );
    if (u != null) _s.setUnit(u);
  }

  Future<void> _pickFormat() async {
    final f = await showModalBottomSheet<String>(
      context: context,
      builder: (c) => SafeArea(
        child: Column(mainAxisSize: MainAxisSize.min, children: [
          Padding(
            padding: EdgeInsets.only(bottom: 8),
            child: Text(tr('Varsayılan kayıt biçimi'), style: TextStyle(fontSize: 18, fontWeight: FontWeight.w700)),
          ),
          ListTile(
            title: Text(tr('DXF (AutoCAD 2000)')),
            trailing: _s.defaultFormat == 'dxf' ? const Icon(Icons.check, color: CG.cyan) : null,
            onTap: () => Navigator.pop(c, 'dxf'),
          ),
          ListTile(
            enabled: false,
            title: Text('DWG'),
            subtitle: Text(tr('DWG yazma henüz desteklenmiyor')),
          ),
        ]),
      ),
    );
    if (f != null) _s.setDefaultFormat(f);
  }

  @override
  Widget build(BuildContext context) {
    return SafeArea(
      child: ListenableBuilder(
        listenable: Listenable.merge([_s, _pro]),
        builder: (context, _) => ListView(
          padding: const EdgeInsets.fromLTRB(20, 12, 20, 28),
          children: [
            Text(tr('Ayarlar'), style: TextStyle(fontSize: 26, fontWeight: FontWeight.w800)),
            const SizedBox(height: 16),
            // kullanıcı kartı
            Card(
              child: Padding(
                padding: const EdgeInsets.all(16),
                child: Row(children: [
                  const CircleAvatar(
                    radius: 26,
                    backgroundColor: CG.cardHi,
                    child: Icon(Icons.person_outline, color: CG.cyan, size: 28),
                  ),
                  const SizedBox(width: 14),
                  Expanded(
                    child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                      Text(tr('Yerel kullanıcı'), style: TextStyle(fontWeight: FontWeight.w700, fontSize: 16)),
                      const SizedBox(height: 2),
                      Text(_pro.isPro ? tr('CADGo Pro üyesi') : tr('Ücretsiz sürüm · hesap gerekmez'),
                          style: TextStyle(color: _pro.isPro ? CG.cyan : CG.textDim, fontSize: 13)),
                    ]),
                  ),
                  if (_pro.isPro) const ProBadge(),
                ]),
              ),
            ),
            const SizedBox(height: 14),
            // Pro kartı
            Container(
              padding: const EdgeInsets.all(18),
              decoration: BoxDecoration(
                borderRadius: BorderRadius.circular(18),
                border: Border.all(color: CG.cyan.withValues(alpha: 0.45)),
                gradient: const LinearGradient(
                    colors: [Color(0xFF0F2A31), Color(0xFF111820)], begin: Alignment.topLeft, end: Alignment.bottomRight),
              ),
              child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                Row(children: [
                  const Icon(Icons.workspace_premium, color: CG.cyan),
                  const SizedBox(width: 8),
                  const Text('CADGo Pro', style: TextStyle(fontSize: 19, fontWeight: FontWeight.w800)),
                  const Spacer(),
                  TextButton(onPressed: () => showProSheet(context), child: Text(tr('Pro özellikleri'))),
                ]),
                const SizedBox(height: 4),
                Text(
                  _pro.isPro
                      ? tr('Pro üyeliğiniz etkin. Aboneliği mağaza hesabınızdan yönetebilirsiniz.')
                      : tr('3B görünüm, gelişmiş düzenleme ve dışa aktarma.'),
                  style: const TextStyle(color: CG.textDim, fontSize: 13.5),
                ),
                if (!_pro.isPro) ...[
                  const SizedBox(height: 14),
                  PlanOptions(selected: _plan, onChanged: (v) => setState(() => _plan = v)),
                  const SizedBox(height: 14),
                  SizedBox(
                    width: double.infinity,
                    child: FilledButton(onPressed: _pro.loading ? null : _buy, child: const Text("Pro'ya Geç")),
                  ),
                  if (_pro.storeError != null) ...[
                    const SizedBox(height: 8),
                    Text(_pro.storeError!, style: const TextStyle(color: CG.warning, fontSize: 12.5)),
                  ],
                ],
              ]),
            ),
            _section(tr('Genel Ayarlar')),
            Card(
              child: Column(children: [
                _switch(Icons.dark_mode_outlined, tr('Karanlık tema'), tr('Çizim zemini koyu'), _s.darkCanvas, _s.setDarkCanvas),
                const Divider(indent: 56),
                _switch(Icons.grid_4x4, tr('Izgara (Grid)'), null, _s.grid, _s.setGrid),
                const Divider(indent: 56),
                _switch(Icons.my_location, tr('Nişangâh (Snap)'), tr('Uç, orta, merkez noktalarını yakala'), _s.snap, _s.setSnap),
                const Divider(indent: 56),
                _tile(Icons.straighten, tr('Ölçü birimi'), trf('{0} ({1})', [_s.unit.name, _s.unit.symbol]), _pickUnit),
                const Divider(indent: 56),
                _tile(Icons.language, tr('Dil'), _s.language.isEmpty ? '${tr('Cihaz dili')} · ${langNames[I18n.lang]}' : langNames[_s.language]!, _pickLanguage),
              ]),
            ),
            _section(tr('Depolama')),
            Card(
              child: Padding(
                padding: const EdgeInsets.all(16),
                child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                  Row(children: [
                    const Icon(Icons.sd_storage_outlined, color: CG.cyan),
                    const SizedBox(width: 14),
                    Expanded(child: Text(tr('Yerel depolama'), style: TextStyle(fontWeight: FontWeight.w600))),
                    Text(trf('{0} · {1} çizim', [fmtSize(_used), _count]), style: const TextStyle(color: CG.textDim)),
                  ]),
                  const SizedBox(height: 12),
                  ClipRRect(
                    borderRadius: BorderRadius.circular(6),
                    child: LinearProgressIndicator(
                      value: _count == 0 ? 0 : (_used / (_used + 50 * 1024 * 1024)).clamp(0.02, 1.0),
                      minHeight: 7,
                      backgroundColor: CG.border,
                      color: CG.cyan,
                    ),
                  ),
                  const SizedBox(height: 8),
                  Text(tr('Çizimler yalnızca bu cihazda saklanır; buluta gönderilmez.'),
                      style: TextStyle(color: CG.textDim, fontSize: 12.5)),
                ]),
              ),
            ),
            _section(tr('Dosya Tercihleri')),
            Card(
              child: Column(children: [
                _tile(Icons.description_outlined, tr('Varsayılan dosya formatı'), _s.defaultFormat.toUpperCase(), _pickFormat),
              ]),
            ),
            _section(tr('Hakkında')),
            Card(
              child: Column(children: [
                _tile(Icons.privacy_tip_outlined, tr('Gizlilik politikası'), '',
                    () => Navigator.push(context, MaterialPageRoute<void>(builder: (_) => const LegalScreen(page: LegalPage.privacy)))),
                const Divider(indent: 56),
                _tile(Icons.support_agent, tr('Destek'), '',
                    () => Navigator.push(context, MaterialPageRoute<void>(builder: (_) => const LegalScreen(page: LegalPage.support)))),
                const Divider(indent: 56),
                _tile(Icons.gavel_outlined, tr('Açık kaynak lisansları'), '',
                    () => showLicensePage(context: context, applicationName: 'CADGo', applicationVersion: CadEngine.version)),
                const Divider(indent: 56),
                _tile(Icons.restore, tr('Satın alımları geri yükle'), '', () async {
                  final e = await _pro.restore();
                  if (context.mounted) showMessage(context, e ?? tr('Geri yükleme istendi'), error: e != null);
                }),
                if (kDebugMode) ...[
                  const Divider(indent: 56),
                  _switch(Icons.bug_report_outlined, tr('Geliştirici: Pro test modu'), tr('Yalnızca geliştirme sürümünde'),
                      _pro.debugPro, _pro.setDebugPro),
                ],
              ]),
            ),
            const SizedBox(height: 16),
            Center(
              child: Text(trf('CADGo · çekirdek {0}', [CadEngine.version]),
                  style: const TextStyle(color: CG.textDim, fontSize: 12)),
            ),
          ],
        ),
      ),
    );
  }

  Widget _section(String t) => Padding(
        padding: const EdgeInsets.only(top: 22, bottom: 10, left: 4),
        child: Text(t, style: const TextStyle(fontSize: 15, fontWeight: FontWeight.w700, color: CG.textDim)),
      );

  Widget _switch(IconData i, String t, String? sub, bool v, ValueChanged<bool> f) => SwitchListTile(
        secondary: Icon(i, color: CG.cyan),
        title: Text(t, style: const TextStyle(fontWeight: FontWeight.w600)),
        subtitle: sub == null ? null : Text(sub, style: const TextStyle(color: CG.textDim, fontSize: 12.5)),
        value: v,
        onChanged: f,
      );

  Widget _tile(IconData i, String t, String value, VoidCallback f) => ListTile(
        leading: Icon(i, color: CG.cyan),
        title: Text(t, style: const TextStyle(fontWeight: FontWeight.w600)),
        trailing: Row(mainAxisSize: MainAxisSize.min, children: [
          Text(value, style: const TextStyle(color: CG.textDim)),
          const SizedBox(width: 4),
          const Icon(Icons.chevron_right, color: CG.textDim),
        ]),
        onTap: f,
      );
}
