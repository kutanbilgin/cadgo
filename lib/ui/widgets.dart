import 'package:material_ui/material_ui.dart';

import '../services/project_store.dart';
import 'project_actions.dart';
import 'theme.dart';

/// CADGo logosu
class CadGoLogo extends StatelessWidget {
  const CadGoLogo({super.key});
  @override
  Widget build(BuildContext context) {
    return Row(mainAxisSize: MainAxisSize.min, children: [
      Container(
        width: 40,
        height: 40,
        decoration: BoxDecoration(
          gradient: const LinearGradient(
              colors: [Color(0xFF1ED6E6), Color(0xFF0B8FA0)], begin: Alignment.topLeft, end: Alignment.bottomRight),
          borderRadius: BorderRadius.circular(11),
        ),
        child: const Icon(Icons.architecture, color: Color(0xFF00262B), size: 26),
      ),
      const SizedBox(width: 10),
      Column(crossAxisAlignment: CrossAxisAlignment.start, mainAxisSize: MainAxisSize.min, children: [
        const Text.rich(TextSpan(children: [
          TextSpan(text: 'CAD', style: TextStyle(color: CG.text)),
          TextSpan(text: 'Go', style: TextStyle(color: CG.cyan)),
        ]), style: TextStyle(fontSize: 22, fontWeight: FontWeight.w800, height: 1.05)),
        Text('INTSOTECH',
            style: TextStyle(color: CG.textDim.withValues(alpha: 0.9), fontSize: 9.5, letterSpacing: 2.4, fontWeight: FontWeight.w600)),
      ]),
    ]);
  }
}

/// Proje satırı (Ana sayfa ve Dosyalar).
class ProjectTile extends StatelessWidget {
  final Project project;
  final VoidCallback? onChanged;
  const ProjectTile(this.project, {super.key, this.onChanged});

  Future<void> _menu(BuildContext context) async {
    final store = ProjectStore.instance;
    final p = project;
    final v = await showModalBottomSheet<String>(
      context: context,
      builder: (c) => SafeArea(
        child: Column(mainAxisSize: MainAxisSize.min, children: [
          ListTile(
            title: Text(p.fileName, style: const TextStyle(fontWeight: FontWeight.w700)),
            subtitle: Text('${fmtSize(p.size)} · ${p.entities} nesne · ${p.layers} katman'),
          ),
          const Divider(),
          ListTile(leading: const Icon(Icons.open_in_new), title: const Text('Aç'), onTap: () => Navigator.pop(c, 'open')),
          ListTile(
              leading: Icon(p.favorite ? Icons.star : Icons.star_border, color: p.favorite ? CG.warning : null),
              title: Text(p.favorite ? 'Favorilerden çıkar' : 'Favorilere ekle'),
              onTap: () => Navigator.pop(c, 'fav')),
          ListTile(leading: const Icon(Icons.drive_file_rename_outline), title: const Text('Yeniden adlandır'), onTap: () => Navigator.pop(c, 'rename')),
          ListTile(leading: const Icon(Icons.copy_outlined), title: const Text('Çoğalt'), onTap: () => Navigator.pop(c, 'dup')),
          ListTile(
              leading: const Icon(Icons.delete_outline, color: CG.danger),
              title: const Text('Sil', style: TextStyle(color: CG.danger)),
              onTap: () => Navigator.pop(c, 'delete')),
        ]),
      ),
    );
    if (!context.mounted || v == null) return;
    switch (v) {
      case 'open':
        await ProjectActions.open(context, p);
      case 'fav':
        await store.setFavorite(p, !p.favorite);
      case 'rename':
        final c = TextEditingController(text: p.name);
        final name = await showDialog<String>(
          context: context,
          builder: (ctx) => AlertDialog(
            title: const Text('Yeniden adlandır'),
            content: TextField(controller: c, autofocus: true),
            actions: [
              TextButton(onPressed: () => Navigator.pop(ctx), child: const Text('İptal')),
              FilledButton(onPressed: () => Navigator.pop(ctx, c.text), child: const Text('Kaydet')),
            ],
          ),
        );
        if (name != null && name.trim().isNotEmpty) await store.rename(p, name);
      case 'dup':
        await store.duplicate(p);
      case 'delete':
        final ok = await showDialog<bool>(
          context: context,
          builder: (ctx) => AlertDialog(
            title: const Text('Silinsin mi?'),
            content: Text('"${p.fileName}" cihazdan kalıcı olarak silinecek.'),
            actions: [
              TextButton(onPressed: () => Navigator.pop(ctx, false), child: const Text('İptal')),
              FilledButton(
                  style: FilledButton.styleFrom(backgroundColor: CG.danger, foregroundColor: Colors.white),
                  onPressed: () => Navigator.pop(ctx, true),
                  child: const Text('Sil')),
            ],
          ),
        );
        if (ok == true) await store.delete(p);
    }
    onChanged?.call();
  }

  @override
  Widget build(BuildContext context) {
    final p = project;
    return InkWell(
      onTap: () => ProjectActions.open(context, p),
      onLongPress: () => _menu(context),
      borderRadius: BorderRadius.circular(14),
      child: Padding(
        padding: const EdgeInsets.symmetric(vertical: 10, horizontal: 4),
        child: Row(children: [
          FormatBadge(p.format),
          const SizedBox(width: 14),
          Expanded(
            child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
              Row(children: [
                Flexible(
                  child: Text(p.fileName,
                      overflow: TextOverflow.ellipsis, style: const TextStyle(fontWeight: FontWeight.w600, fontSize: 15)),
                ),
                if (p.favorite) ...[
                  const SizedBox(width: 6),
                  const Icon(Icons.star, size: 15, color: CG.warning),
                ],
              ]),
              const SizedBox(height: 3),
              Text('${fmtSize(p.size)}  ·  ${fmtDate(p.modified)}',
                  style: const TextStyle(color: CG.textDim, fontSize: 12.5)),
            ]),
          ),
          IconButton(onPressed: () => _menu(context), icon: const Icon(Icons.more_vert, color: CG.textDim)),
        ]),
      ),
    );
  }
}

/// Izgara görünümü kartı
class ProjectCard extends StatelessWidget {
  final Project project;
  const ProjectCard(this.project, {super.key});
  @override
  Widget build(BuildContext context) {
    final p = project;
    return Card(
      child: InkWell(
        borderRadius: BorderRadius.circular(16),
        onTap: () => ProjectActions.open(context, p),
        onLongPress: () => ProjectTile(p)._menu(context),
        child: Padding(
          padding: const EdgeInsets.all(14),
          child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
            Expanded(
              child: Container(
                decoration: BoxDecoration(color: CG.canvasDark, borderRadius: BorderRadius.circular(10)),
                alignment: Alignment.center,
                child: FormatBadge(p.format, size: 52),
              ),
            ),
            const SizedBox(height: 10),
            Text(p.fileName, maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(fontWeight: FontWeight.w600)),
            const SizedBox(height: 2),
            Text('${fmtSize(p.size)} · ${fmtDate(p.modified)}',
                maxLines: 1, overflow: TextOverflow.ellipsis, style: const TextStyle(color: CG.textDim, fontSize: 12)),
          ]),
        ),
      ),
    );
  }
}

class SectionTitle extends StatelessWidget {
  final String text;
  final Widget? trailing;
  const SectionTitle(this.text, {super.key, this.trailing});
  @override
  Widget build(BuildContext context) => Padding(
        padding: const EdgeInsets.only(top: 22, bottom: 8),
        child: Row(children: [
          Text(text, style: const TextStyle(fontSize: 18, fontWeight: FontWeight.w700)),
          const Spacer(),
          ?trailing,
        ]),
      );
}
