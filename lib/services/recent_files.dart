import 'dart:convert';

import 'package:flutter/foundation.dart';
import 'package:shared_preferences/shared_preferences.dart';

class RecentFile {
  final String path;
  final String name;
  final DateTime opened;
  RecentFile(this.path, this.name, this.opened);

  Map<String, dynamic> toJson() =>
      {'path': path, 'name': name, 'opened': opened.millisecondsSinceEpoch};

  static RecentFile fromJson(Map<String, dynamic> j) => RecentFile(
      j['path'] as String,
      j['name'] as String,
      DateTime.fromMillisecondsSinceEpoch(j['opened'] as int));
}

/// Son açılan dosyalar (yalnızca cihazda, bulut yok).
class RecentFiles {
  static const _key = 'recent_files_v1';
  static const _max = 20;

  static Future<List<RecentFile>> load() async {
    if (kIsWeb) return [];
    final prefs = await SharedPreferences.getInstance();
    final raw = prefs.getString(_key);
    if (raw == null) return [];
    try {
      final list = (jsonDecode(raw) as List).cast<Map<String, dynamic>>();
      return list.map(RecentFile.fromJson).toList();
    } catch (_) {
      return [];
    }
  }

  static Future<void> add(String path, String name) async {
    if (kIsWeb) return;
    final list = await load();
    list.removeWhere((r) => r.path == path);
    list.insert(0, RecentFile(path, name, DateTime.now()));
    if (list.length > _max) list.removeRange(_max, list.length);
    await _save(list);
  }

  static Future<void> remove(String path) async {
    final list = await load();
    list.removeWhere((r) => r.path == path);
    await _save(list);
  }

  static Future<void> _save(List<RecentFile> list) async {
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString(_key, jsonEncode(list.map((e) => e.toJson()).toList()));
  }
}
