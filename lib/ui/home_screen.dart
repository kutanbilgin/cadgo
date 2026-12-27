import 'dart:io' show File;

import 'package:file_picker/file_picker.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/services.dart' show rootBundle;
import 'package:material_ui/material_ui.dart';

import '../services/recent_files.dart';
import 'viewer_screen.dart';

class HomeScreen extends StatefulWidget {
  const HomeScreen({super.key});

  @override
  State<HomeScreen> createState() => _HomeScreenState();
}

class _HomeScreenState extends State<HomeScreen> {
  List<RecentFile> _recent = [];

  @override
  void initState() {
    super.initState();
    _loadRecent();
  }

  Future<void> _loadRecent() async {
    final r = await RecentFiles.load();
    if (mounted) setState(() => _recent = r);
  }

  Future<void> _pick() async {
    final files = await FilePicker.pickFiles(type: FileType.any);
    if (files.isEmpty || !mounted) return;
    final f = files.first;
    final path = f.path;
    if (path != null && !kIsWeb) await RecentFiles.add(path, f.name);
    _open(f.name, f.readAsBytes);
  }

  void _open(String name, Future<Uint8List> Function() read) async {
    await Navigator.push(
      context,
      MaterialPageRoute(builder: (_) => ViewerScreen(fileName: name, readBytes: read)),
    );
    _loadRecent();
  }

  void _openSample() {
    _open('ornek_plan.dxf', () async {
      final data = await rootBundle.load('assets/samples/ornek_plan.dxf');
      return data.buffer.asUint8List(data.offsetInBytes, data.lengthInBytes);
    });
  }

  void _openRecent(RecentFile r) {
    if (kIsWeb) return;
    final file = File(r.path);
    if (!file.existsSync()) {
      ScaffoldMessenger.of(context).showSnackBar(
          const SnackBar(content: Text('Dosya artık bulunamıyor. Listeden kaldırıldı.')));
      RecentFiles.remove(r.path).then((_) => _loadRecent());
      return;
    }
    RecentFiles.add(r.path, r.name);
    _open(r.name, file.readAsBytes);
  }

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Scaffold(
      appBar: AppBar(
        title: Row(children: [
          Container(
            padding: const EdgeInsets.all(6),
            decoration: BoxDecoration(
                color: theme.colorScheme.primary, borderRadius: BorderRadius.circular(8)),
            child: const Icon(Icons.architecture, color: Colors.white, size: 20),
          ),
          const SizedBox(width: 10),
          const Text('CadGo', style: TextStyle(fontWeight: FontWeight.w700)),
        ]),
      ),
      body: ListView(padding: const EdgeInsets.all(16), children: [
        _HeroCard(onOpen: _pick, onSample: _openSample),
        const SizedBox(height: 24),
        Row(children: [
          Text('Son açılanlar', style: theme.textTheme.titleMedium),
          const Spacer(),
          if (_recent.isNotEmpty) Text('${_recent.length}', style: theme.textTheme.bodySmall),
        ]),
        const SizedBox(height: 8),
        if (_recent.isEmpty)
          Padding(
            padding: const EdgeInsets.symmetric(vertical: 32),
            child: Column(children: [
              Icon(Icons.folder_open, size: 48, color: theme.disabledColor),
              const SizedBox(height: 8),
              Text('Henüz dosya açılmadı', style: TextStyle(color: theme.disabledColor)),
            ]),
          )
        else
          for (final r in _recent)
            Card(
              child: ListTile(
                leading: _FileBadge(name: r.name),
                title: Text(r.name, maxLines: 1, overflow: TextOverflow.ellipsis),
                subtitle: Text(_fmtDate(r.opened)),
                trailing: IconButton(
                  icon: const Icon(Icons.close),
                  tooltip: 'Listeden kaldır',
                  onPressed: () async {
                    await RecentFiles.remove(r.path);
                    _loadRecent();
                  },
                ),
                onTap: () => _openRecent(r),
              ),
            ),
      ]),
    );
  }

  String _fmtDate(DateTime d) {
    String two(int v) => v.toString().padLeft(2, '0');
    return '${two(d.day)}.${two(d.month)}.${d.year} ${two(d.hour)}:${two(d.minute)}';
  }
}

class _HeroCard extends StatelessWidget {
  final VoidCallback onOpen;
  final VoidCallback onSample;
  const _HeroCard({required this.onOpen, required this.onSample});

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    return Container(
      padding: const EdgeInsets.all(20),
      decoration: BoxDecoration(
        gradient: LinearGradient(
          colors: [theme.colorScheme.primary, theme.colorScheme.tertiary],
          begin: Alignment.topLeft,
          end: Alignment.bottomRight,
        ),
        borderRadius: BorderRadius.circular(20),
      ),
      child: Column(crossAxisAlignment: CrossAxisAlignment.start, children: [
        const Text('DWG ve DXF çizimlerinizi\nher yerde açın',
            style: TextStyle(color: Colors.white, fontSize: 22, fontWeight: FontWeight.w700, height: 1.25)),
        const SizedBox(height: 8),
        const Text('Yakınlaştırın, katmanları yönetin, ölçün. Reklamsız, internet gerektirmez.',
            style: TextStyle(color: Colors.white70)),
        const SizedBox(height: 16),
        Row(children: [
          FilledButton.icon(
            style: FilledButton.styleFrom(
                backgroundColor: Colors.white, foregroundColor: theme.colorScheme.primary),
            onPressed: onOpen,
            icon: const Icon(Icons.file_open),
            label: const Text('Dosya aç'),
          ),
          const SizedBox(width: 12),
          OutlinedButton(
            style: OutlinedButton.styleFrom(
                foregroundColor: Colors.white, side: const BorderSide(color: Colors.white70)),
            onPressed: onSample,
            child: const Text('Örnek çizim'),
          ),
        ]),
      ]),
    );
  }
}

class _FileBadge extends StatelessWidget {
  final String name;
  const _FileBadge({required this.name});

  @override
  Widget build(BuildContext context) {
    final ext = name.contains('.') ? name.split('.').last.toUpperCase() : '?';
    final color = ext == 'DWG' ? Colors.indigo : Colors.teal;
    return Container(
      width: 44,
      height: 44,
      alignment: Alignment.center,
      decoration: BoxDecoration(
          color: color.withValues(alpha: 0.15), borderRadius: BorderRadius.circular(10)),
      child: Text(ext, style: TextStyle(color: color, fontWeight: FontWeight.w700, fontSize: 12)),
    );
  }
}
