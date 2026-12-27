import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:path_provider/path_provider.dart';
import 'package:sqflite/sqflite.dart';
import 'package:sqflite_common_ffi/sqflite_ffi.dart' as ffi;
import '../l10n/i18n.dart';

/// Cihazda saklanan bir çizim projesi.
class Project {
  final int id;
  final String name;
  final String file; // proje klasöründeki dosya adı
  final String format; // dxf / dwg
  final int size;
  final DateTime created;
  final DateTime modified;
  final DateTime opened;
  final bool favorite;
  final int entities;
  final int layers;

  Project({
    required this.id,
    required this.name,
    required this.file,
    required this.format,
    required this.size,
    required this.created,
    required this.modified,
    required this.opened,
    required this.favorite,
    required this.entities,
    required this.layers,
  });

  factory Project.fromRow(Map<String, Object?> r) => Project(
        id: r['id'] as int,
        name: r['name'] as String,
        file: r['file'] as String,
        format: r['format'] as String,
        size: r['size'] as int,
        created: DateTime.fromMillisecondsSinceEpoch(r['created'] as int),
        modified: DateTime.fromMillisecondsSinceEpoch(r['modified'] as int),
        opened: DateTime.fromMillisecondsSinceEpoch(r['opened'] as int),
        favorite: (r['favorite'] as int) != 0,
        entities: r['entities'] as int,
        layers: r['layers'] as int,
      );

  String get fileName => '$name.$format';
}

enum ProjectSort { nameAsc, nameDesc, modifiedDesc, sizeDesc }

extension ProjectSortLabel on ProjectSort {
  String get label => switch (this) {
        ProjectSort.nameAsc => tr('Ad (A-Z)'),
        ProjectSort.nameDesc => tr('Ad (Z-A)'),
        ProjectSort.modifiedDesc => tr('Son değişiklik'),
        ProjectSort.sizeDesc => tr('Boyut'),
      };
  String get sql => switch (this) {
        ProjectSort.nameAsc => 'name COLLATE NOCASE ASC',
        ProjectSort.nameDesc => 'name COLLATE NOCASE DESC',
        ProjectSort.modifiedDesc => 'modified DESC',
        ProjectSort.sizeDesc => 'size DESC',
      };
}

/// SQLite ile yerel proje kaydı. Dosyalar uygulama klasöründe tutulur;
/// hiçbir veri cihaz dışına gönderilmez.
class ProjectStore extends ChangeNotifier {
  static final ProjectStore instance = ProjectStore._();
  ProjectStore._();

  Database? _db;
  late Directory _dir;

  Directory get directory => _dir;

  Future<void> init() async {
    if (_db != null) return;
    if (!kIsWeb && (Platform.isLinux || Platform.isWindows)) {
      ffi.sqfliteFfiInit();
      databaseFactory = ffi.databaseFactoryFfi;
    }
    final docs = await getApplicationSupportDirectory();
    _dir = Directory('${docs.path}/CadGo/projeler');
    await _dir.create(recursive: true);
    _db = await openDatabase(
      '${docs.path}/CadGo/cadgo.db',
      version: 1,
      onCreate: (db, v) async {
        await db.execute('''
          CREATE TABLE projects(
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            file TEXT NOT NULL UNIQUE,
            format TEXT NOT NULL,
            size INTEGER NOT NULL DEFAULT 0,
            created INTEGER NOT NULL,
            modified INTEGER NOT NULL,
            opened INTEGER NOT NULL,
            favorite INTEGER NOT NULL DEFAULT 0,
            entities INTEGER NOT NULL DEFAULT 0,
            layers INTEGER NOT NULL DEFAULT 0
          )''');
        await db.execute('CREATE INDEX idx_opened ON projects(opened DESC)');
      },
    );
  }

  Database get db => _db!;

  File fileOf(Project p) => File('${_dir.path}/${p.file}');

  Future<List<Project>> list({
    String query = '',
    String? format,
    bool favoritesOnly = false,
    ProjectSort sort = ProjectSort.nameAsc,
  }) async {
    final where = <String>[];
    final args = <Object>[];
    if (query.trim().isNotEmpty) {
      where.add('name LIKE ?');
      args.add('%${query.trim()}%');
    }
    if (format != null) {
      where.add('format = ?');
      args.add(format);
    }
    if (favoritesOnly) where.add('favorite = 1');
    final rows = await db.query('projects',
        where: where.isEmpty ? null : where.join(' AND '), whereArgs: args, orderBy: sort.sql);
    return rows.map(Project.fromRow).toList();
  }

  Future<List<Project>> recent([int limit = 5]) async {
    final rows = await db.query('projects', orderBy: 'opened DESC', limit: limit);
    return rows.map(Project.fromRow).toList();
  }

  Future<Project?> get(int id) async {
    final rows = await db.query('projects', where: 'id = ?', whereArgs: [id]);
    return rows.isEmpty ? null : Project.fromRow(rows.first);
  }

  String _safe(String name) {
    final s = name.replaceAll(RegExp(r'[\\/:*?"<>|\x00-\x1F]'), '_').trim();
    return s.isEmpty ? 'cizim' : s;
  }

  Future<String> _uniqueFile(String base, String ext) async {
    var n = 0;
    while (true) {
      final f = n == 0 ? '$base.$ext' : '$base ($n).$ext';
      final exists = await File('${_dir.path}/$f').exists() ||
          (await db.query('projects', where: 'file = ?', whereArgs: [f])).isNotEmpty;
      if (!exists) return f;
      n++;
    }
  }

  /// Yeni proje kaydı oluşturur ve dosyayı yazar.
  Future<Project> create({
    required String name,
    required String format,
    required Uint8List bytes,
    int entities = 0,
    int layers = 0,
  }) async {
    final base = _safe(name);
    final file = await _uniqueFile(base, format);
    await File('${_dir.path}/$file').writeAsBytes(bytes, flush: true);
    final now = DateTime.now().millisecondsSinceEpoch;
    final id = await db.insert('projects', {
      'name': base,
      'file': file,
      'format': format,
      'size': bytes.length,
      'created': now,
      'modified': now,
      'opened': now,
      'favorite': 0,
      'entities': entities,
      'layers': layers,
    });
    notifyListeners();
    return (await get(id))!;
  }

  /// Proje dosyasını yeni içerikle günceller (kaydet).
  Future<Project> save(Project p, Uint8List bytes, {required String format, int? entities, int? layers}) async {
    var file = p.file;
    if (format != p.format) {
      // Biçim değişti (ör. DWG kaynağı DXF olarak kaydedildi): yeni dosya.
      file = await _uniqueFile(_safe(p.name), format);
    }
    final f = File('${_dir.path}/$file');
    final tmp = File('${f.path}.tmp');
    await tmp.writeAsBytes(bytes, flush: true);
    await tmp.rename(f.path);
    if (file != p.file) {
      final old = fileOf(p);
      if (await old.exists()) await old.delete();
    }
    await db.update(
        'projects',
        {
          'file': file,
          'format': format,
          'size': bytes.length,
          'modified': DateTime.now().millisecondsSinceEpoch,
          'entities': ?entities,
          'layers': ?layers,
        },
        where: 'id = ?',
        whereArgs: [p.id]);
    notifyListeners();
    return (await get(p.id))!;
  }

  Future<void> touch(Project p, {int? entities, int? layers}) async {
    await db.update(
        'projects',
        {
          'opened': DateTime.now().millisecondsSinceEpoch,
          'entities': ?entities,
          'layers': ?layers,
        },
        where: 'id = ?',
        whereArgs: [p.id]);
    notifyListeners();
  }

  Future<void> setFavorite(Project p, bool v) async {
    await db.update('projects', {'favorite': v ? 1 : 0}, where: 'id = ?', whereArgs: [p.id]);
    notifyListeners();
  }

  Future<Project> rename(Project p, String name) async {
    final base = _safe(name);
    final file = await _uniqueFile(base, p.format);
    await fileOf(p).rename('${_dir.path}/$file');
    await db.update('projects', {'name': base, 'file': file}, where: 'id = ?', whereArgs: [p.id]);
    notifyListeners();
    return (await get(p.id))!;
  }

  Future<Project> duplicate(Project p) async {
    final bytes = await fileOf(p).readAsBytes();
    return create(
        name: trf('{0} kopya', [p.name]), format: p.format, bytes: bytes, entities: p.entities, layers: p.layers);
  }

  Future<void> delete(Project p) async {
    final f = fileOf(p);
    if (await f.exists()) await f.delete();
    await db.delete('projects', where: 'id = ?', whereArgs: [p.id]);
    notifyListeners();
  }

  Future<int> totalSize() async {
    final r = await db.rawQuery('SELECT COALESCE(SUM(size),0) AS s, COUNT(*) AS c FROM projects');
    return (r.first['s'] as int?) ?? 0;
  }

  Future<int> count() async {
    final r = await db.rawQuery('SELECT COUNT(*) AS c FROM projects');
    return (r.first['c'] as int?) ?? 0;
  }
}
