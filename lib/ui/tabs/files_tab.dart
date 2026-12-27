import 'package:material_ui/material_ui.dart';

import '../../services/project_store.dart';
import '../project_actions.dart';
import '../theme.dart';
import '../widgets.dart';
import '../../l10n/i18n.dart';

class FilesTab extends StatefulWidget {
  const FilesTab({super.key});

  @override
  State<FilesTab> createState() => _FilesTabState();
}

class _FilesTabState extends State<FilesTab> {
  final _store = ProjectStore.instance;
  String _query = '';
  String _filter = 'all';
  ProjectSort _sort = ProjectSort.nameAsc;
  bool _grid = false;
  List<Project> _items = [];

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
    final r = await _store.list(
      query: _query,
      format: _filter == 'dwg' || _filter == 'dxf' ? _filter : null,
      favoritesOnly: _filter == 'fav',
      sort: _sort,
    );
    if (mounted) setState(() => _items = r);
  }

  Future<void> _pickSort() async {
    final s = await showModalBottomSheet<ProjectSort>(
      context: context,
      builder: (c) => SafeArea(
        child: Column(mainAxisSize: MainAxisSize.min, children: [
          Padding(
            padding: EdgeInsets.only(bottom: 8),
            child: Text(tr('Sırala'), style: TextStyle(fontSize: 18, fontWeight: FontWeight.w700)),
          ),
          for (final v in ProjectSort.values)
            ListTile(
              title: Text(v.label),
              trailing: v == _sort ? const Icon(Icons.check, color: CG.cyan) : null,
              onTap: () => Navigator.pop(c, v),
            ),
        ]),
      ),
    );
    if (s != null) {
      _sort = s;
      _load();
    }
  }

  @override
  Widget build(BuildContext context) {
    Widget chip(String id, String label) {
      final sel = _filter == id;
      return Padding(
        padding: const EdgeInsets.only(right: 8),
        child: ChoiceChip(
          label: Text(label),
          selected: sel,
          showCheckmark: false,
          onSelected: (_) {
            _filter = id;
            _load();
          },
          selectedColor: CG.cyan,
          backgroundColor: CG.card,
          labelStyle: TextStyle(color: sel ? const Color(0xFF00262B) : CG.text, fontWeight: FontWeight.w600),
          side: BorderSide(color: sel ? CG.cyan : CG.border),
          shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(20)),
        ),
      );
    }

    return SafeArea(
      child: Padding(
        padding: const EdgeInsets.fromLTRB(20, 12, 20, 0),
        child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
          Row(children: [
            Text(tr('Dosyalar'), style: TextStyle(fontSize: 26, fontWeight: FontWeight.w800)),
            const Spacer(),
            IconButton(
              tooltip: tr('Dosya içe aktar'),
              onPressed: () => ProjectActions.importFile(context),
              icon: const Icon(Icons.add_circle_outline, color: CG.cyan, size: 28),
            ),
          ]),
          const SizedBox(height: 12),
          Row(children: [
            Expanded(
              child: TextField(
                decoration: InputDecoration(
                  hintText: tr('Dosya ara'),
                  prefixIcon: Icon(Icons.search),
                  contentPadding: EdgeInsets.symmetric(vertical: 12),
                ),
                onChanged: (v) {
                  _query = v;
                  _load();
                },
              ),
            ),
            const SizedBox(width: 10),
            Material(
              color: CG.card,
              shape: RoundedRectangleBorder(
                  borderRadius: BorderRadius.circular(14), side: const BorderSide(color: CG.border)),
              child: InkWell(
                borderRadius: BorderRadius.circular(14),
                onTap: _pickSort,
                child: const SizedBox(width: 50, height: 50, child: Icon(Icons.tune)),
              ),
            ),
          ]),
          const SizedBox(height: 12),
          SingleChildScrollView(
            scrollDirection: Axis.horizontal,
            child: Row(children: [
              chip('all', tr('Tümü')),
              chip('dwg', 'DWG'),
              chip('dxf', 'DXF'),
              chip('fav', tr('Favoriler')),
            ]),
          ),
          const SizedBox(height: 6),
          Row(children: [
            TextButton.icon(
              onPressed: _pickSort,
              icon: const Icon(Icons.sort, size: 18, color: CG.textDim),
              label: Text(_sort.label, style: const TextStyle(color: CG.text)),
            ),
            const Spacer(),
            IconButton(
              onPressed: () => setState(() => _grid = false),
              icon: Icon(Icons.view_list, color: _grid ? CG.textDim : CG.cyan),
            ),
            IconButton(
              onPressed: () => setState(() => _grid = true),
              icon: Icon(Icons.grid_view, color: _grid ? CG.cyan : CG.textDim),
            ),
          ]),
          Expanded(
            child: _items.isEmpty
                ? Center(
                    child: Column(mainAxisSize: MainAxisSize.min, children: [
                      const Icon(Icons.folder_off_outlined, size: 48, color: CG.textDim),
                      const SizedBox(height: 10),
                      Text(_query.isEmpty && _filter == 'all' ? tr('Henüz dosya yok') : tr('Sonuç bulunamadı'),
                          style: const TextStyle(color: CG.textDim)),
                    ]),
                  )
                : _grid
                    ? GridView.builder(
                        padding: const EdgeInsets.only(bottom: 20),
                        gridDelegate: const SliverGridDelegateWithMaxCrossAxisExtent(
                            maxCrossAxisExtent: 220, childAspectRatio: 0.9, mainAxisSpacing: 12, crossAxisSpacing: 12),
                        itemCount: _items.length,
                        itemBuilder: (_, i) => ProjectCard(_items[i]),
                      )
                    : ListView.separated(
                        padding: const EdgeInsets.only(bottom: 20),
                        itemCount: _items.length,
                        separatorBuilder: (_, _) => const Divider(indent: 64),
                        itemBuilder: (_, i) => ProjectTile(_items[i]),
                      ),
          ),
        ]),
      ),
    );
  }
}
