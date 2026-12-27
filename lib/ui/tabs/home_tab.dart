import 'package:flutter/services.dart' show rootBundle;
import 'package:material_ui/material_ui.dart';

import '../../services/project_store.dart';
import '../project_actions.dart';
import '../theme.dart';
import '../widgets.dart';

class HomeTab extends StatefulWidget {
  final VoidCallback onSeeAll;
  const HomeTab({super.key, required this.onSeeAll});

  @override
  State<HomeTab> createState() => _HomeTabState();
}

class _HomeTabState extends State<HomeTab> {
  final _store = ProjectStore.instance;
  List<Project> _recent = [];

  @override
  void initState() {
    super.initState();
    _store.addListener(_load);
    _load();
  }

  @override
  void dispose() {
    _store.removeListener(_load);
    super.dispose();
  }

  Future<void> _load() async {
    final r = await _store.recent(6);
    if (mounted) setState(() => _recent = r);
  }

  Future<void> _sample() async {
    final data = await rootBundle.load('assets/samples/ornek_plan.dxf');
    if (!mounted) return;
    await ProjectActions.openSample(context, data.buffer.asUint8List());
  }

  @override
  Widget build(BuildContext context) {
    return SafeArea(
      child: ListView(
        padding: const EdgeInsets.fromLTRB(20, 12, 20, 24),
        children: [
          Row(children: [
            const CadGoLogo(),
            const Spacer(),
            IconButton(
              tooltip: 'Bildirimler',
              onPressed: () => showMessage(context, 'Yeni bildirim yok'),
              icon: const Icon(Icons.notifications_none, size: 26),
            ),
          ]),
          const SizedBox(height: 26),
          Container(
            padding: const EdgeInsets.all(22),
            decoration: BoxDecoration(
              borderRadius: BorderRadius.circular(22),
              border: Border.all(color: CG.border),
              gradient: const LinearGradient(
                colors: [Color(0xFF12222B), Color(0xFF0E151C)],
                begin: Alignment.topLeft,
                end: Alignment.bottomRight,
              ),
            ),
            child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
              const Text.rich(
                TextSpan(children: [
                  TextSpan(text: 'Profesyonel CAD\nçizimleri '),
                  TextSpan(text: 'mobilde.', style: TextStyle(color: CG.cyan)),
                ]),
                style: TextStyle(fontSize: 28, fontWeight: FontWeight.w800, height: 1.2),
              ),
              const SizedBox(height: 10),
              const Text('DWG ve DXF çizimlerinizi açın, düzenleyin ve cihazınızda saklayın.',
                  style: TextStyle(color: CG.textDim, fontSize: 14.5, height: 1.4)),
              const SizedBox(height: 22),
              Row(children: [
                Expanded(
                  child: FilledButton.icon(
                    onPressed: () => ProjectActions.importFile(context),
                    icon: const Icon(Icons.folder_open),
                    label: const Text('DWG Aç'),
                  ),
                ),
                const SizedBox(width: 12),
                Expanded(
                  child: OutlinedButton.icon(
                    onPressed: () => ProjectActions.newDrawing(context),
                    icon: const Icon(Icons.add),
                    label: const Text('Yeni çizim'),
                  ),
                ),
              ]),
            ]),
          ),
          SectionTitle('Son çizimler',
              trailing: TextButton(onPressed: widget.onSeeAll, child: const Text('Tümünü gör'))),
          if (_recent.isEmpty)
            Card(
              child: Padding(
                padding: const EdgeInsets.all(20),
                child: Column(children: [
                  const Icon(Icons.draw_outlined, size: 40, color: CG.textDim),
                  const SizedBox(height: 10),
                  const Text('Henüz çizim yok', style: TextStyle(fontWeight: FontWeight.w600)),
                  const SizedBox(height: 4),
                  const Text('Bir dosya açın, yeni çizim başlatın veya örnek planı inceleyin.',
                      textAlign: TextAlign.center, style: TextStyle(color: CG.textDim, fontSize: 13)),
                  const SizedBox(height: 12),
                  TextButton.icon(onPressed: _sample, icon: const Icon(Icons.map_outlined), label: const Text('Örnek planı aç')),
                ]),
              ),
            )
          else
            Card(
              child: Padding(
                padding: const EdgeInsets.symmetric(horizontal: 10, vertical: 4),
                child: Column(children: [
                  for (var i = 0; i < _recent.length; i++) ...[
                    if (i > 0) const Divider(indent: 64),
                    ProjectTile(_recent[i]),
                  ],
                ]),
              ),
            ),
        ],
      ),
    );
  }
}
