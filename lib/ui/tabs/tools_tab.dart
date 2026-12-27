import 'package:material_ui/material_ui.dart';

import '../../services/pro.dart';
import '../../services/project_store.dart';
import '../editor/editor_screen.dart';
import '../project_actions.dart';
import '../theme.dart';

class _ToolInfo {
  final Tool tool;
  final IconData icon;
  final String title;
  final String desc;
  final ProFeature? pro;
  // Şu an Pro'ya bağlı araç yok; alan ileride kullanılmak üzere duruyor.
  // ignore: unused_element_parameter
  const _ToolInfo(this.tool, this.icon, this.title, this.desc, [this.pro]);
}

const _tools = [
  _ToolInfo(Tool.select, Icons.near_me_outlined, 'Seç', 'Nesneleri seçin, taşıyın, kopyalayın ve silin'),
  _ToolInfo(Tool.line, Icons.horizontal_rule, 'Çizgi', 'İki nokta arasında düz çizgi çizin'),
  _ToolInfo(Tool.polyline, Icons.polyline_outlined, 'Poliçizgi', 'Birleşik çizgi parçaları oluşturun'),
  _ToolInfo(Tool.circle, Icons.circle_outlined, 'Daire', 'Merkez ve yarıçap ile daire çizin'),
  _ToolInfo(Tool.arc, Icons.architecture, 'Yay', 'Üç noktadan geçen yay çizin'),
  _ToolInfo(Tool.rect, Icons.crop_square, 'Dikdörtgen', 'İki köşe ile dikdörtgen çizin'),
  _ToolInfo(Tool.text, Icons.text_fields, 'Metin', 'Çizime metin ve not ekleyin'),
  _ToolInfo(Tool.dimension, Icons.straighten, 'Ölçülendirme', 'Hizalı ölçü çizgisi ekleyin'),
  _ToolInfo(Tool.measure, Icons.square_foot, 'Ölç', 'Mesafe, açı ve alan ölçün'),
  _ToolInfo(Tool.select, Icons.layers_outlined, 'Katmanlar', 'Katmanları gösterin, gizleyin ve kilitleyin'),
];

class ToolsTab extends StatelessWidget {
  const ToolsTab({super.key});

  Future<void> _start(BuildContext context, _ToolInfo t) async {
    if (t.pro != null && !ProService.instance.has(t.pro!)) {
      // Kart açılır; araç düzenleyicide Pro ister.
    }
    final recent = await ProjectStore.instance.recent(1);
    if (!context.mounted) return;
    final choice = await showModalBottomSheet<String>(
      context: context,
      builder: (c) => SafeArea(
        child: Column(mainAxisSize: MainAxisSize.min, children: [
          Padding(
            padding: const EdgeInsets.only(bottom: 8),
            child: Text(t.title, style: const TextStyle(fontSize: 18, fontWeight: FontWeight.w700)),
          ),
          if (recent.isNotEmpty)
            ListTile(
              leading: const Icon(Icons.history),
              title: Text('${recent.first.fileName} ile devam et'),
              onTap: () => Navigator.pop(c, 'recent'),
            ),
          ListTile(leading: const Icon(Icons.add), title: const Text('Yeni çizimde kullan'), onTap: () => Navigator.pop(c, 'new')),
          ListTile(
              leading: const Icon(Icons.folder_open), title: const Text('Dosya açıp kullan'), onTap: () => Navigator.pop(c, 'open')),
        ]),
      ),
    );
    if (!context.mounted || choice == null) return;
    switch (choice) {
      case 'recent':
        await ProjectActions.open(context, recent.first, tool: t.pro != null && !ProService.instance.has(t.pro!) ? Tool.select : t.tool);
      case 'new':
        await ProjectActions.newDrawing(context, tool: t.pro != null && !ProService.instance.has(t.pro!) ? Tool.select : t.tool);
      case 'open':
        await ProjectActions.importFile(context);
    }
  }

  @override
  Widget build(BuildContext context) {
    final pro = ProService.instance;
    return SafeArea(
      child: ListenableBuilder(
        listenable: pro,
        builder: (context, _) => CustomScrollView(slivers: [
          const SliverPadding(
            padding: EdgeInsets.fromLTRB(20, 16, 20, 4),
            sliver: SliverToBoxAdapter(
              child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                Text('Araçlar', style: TextStyle(fontSize: 26, fontWeight: FontWeight.w800)),
                SizedBox(height: 4),
                Text('Çizim ve düzenleme araçları', style: TextStyle(color: CG.textDim)),
              ]),
            ),
          ),
          SliverPadding(
            padding: const EdgeInsets.fromLTRB(20, 12, 20, 24),
            sliver: SliverGrid(
              gridDelegate: const SliverGridDelegateWithMaxCrossAxisExtent(
                  maxCrossAxisExtent: 240, mainAxisSpacing: 12, crossAxisSpacing: 12, childAspectRatio: 1.05),
              delegate: SliverChildBuilderDelegate(
                childCount: _tools.length,
                (context, i) {
                  final t = _tools[i];
                  final locked = t.pro != null && !pro.has(t.pro!);
                  return Card(
                    child: InkWell(
                      borderRadius: BorderRadius.circular(16),
                      onTap: () => _start(context, t),
                      child: Padding(
                        padding: const EdgeInsets.all(16),
                        child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
                          Row(children: [
                            Container(
                              width: 46,
                              height: 46,
                              decoration: BoxDecoration(
                                color: CG.cyan.withValues(alpha: 0.12),
                                borderRadius: BorderRadius.circular(13),
                              ),
                              child: Icon(t.icon, color: CG.cyan, size: 25),
                            ),
                            const Spacer(),
                            if (locked) const ProBadge(),
                          ]),
                          const Spacer(),
                          Text(t.title, style: const TextStyle(fontWeight: FontWeight.w700, fontSize: 16)),
                          const SizedBox(height: 4),
                          Text(t.desc,
                              maxLines: 2,
                              overflow: TextOverflow.ellipsis,
                              style: const TextStyle(color: CG.textDim, fontSize: 12.5, height: 1.3)),
                        ]),
                      ),
                    ),
                  );
                },
              ),
            ),
          ),
        ]),
      ),
    );
  }
}
