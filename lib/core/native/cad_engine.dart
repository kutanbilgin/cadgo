import 'dart:async';
import 'dart:convert';
import 'dart:ffi';
import 'dart:isolate';
import 'dart:typed_data';

import 'package:ffi/ffi.dart';

import '../scene/scene.dart';
import '../scene/scene_decoder.dart';
import 'bindings.dart';
import '../../l10n/i18n.dart';

/// Motorun açamadığı dosyalar ve desteklenmeyen işlemler için hata.
class CadException implements Exception {
  final String message;
  CadException(this.message);
  @override
  String toString() => message;
}

/// Bir komutun sonucu ve motor durumu.
class CommandResult {
  final bool ok;
  final String? error;
  final dynamic data;
  final int revision;
  final bool canUndo, canRedo, dirty;
  final String? undoLabel, redoLabel;
  final List<int> selection;
  final String currentLayer;

  CommandResult._(Map<String, dynamic> j)
      : ok = j['ok'] == true,
        error = j['error'] as String?,
        data = j['data'],
        revision = (j['revision'] as num?)?.toInt() ?? 0,
        canUndo = j['can_undo'] == true,
        canRedo = j['can_redo'] == true,
        dirty = j['dirty'] == true,
        undoLabel = j['undo_label'] as String?,
        redoLabel = j['redo_label'] as String?,
        selection = [for (final v in (j['selection'] as List? ?? const [])) (v as num).toInt()],
        currentLayer = j['current_layer'] as String? ?? '0';
}

Uint8List _take(Pointer<Uint8> p, int len) {
  if (p == nullptr) return Uint8List(0);
  final out = Uint8List.fromList(p.asTypedList(len));
  cgBytesFree(p, len);
  return out;
}

String _takeStr(Pointer<Utf8> p) {
  if (p == nullptr) return '';
  final s = p.toDartString();
  cgStringFree(p);
  return s;
}

/// Rust CAD çekirdeğine bağlı bir çizim oturumu.
///
/// Tüm çağrılar sıraya alınır: arka planda sahne üretilirken motor
/// aynı anda değiştirilemez.
class CadEngine {
  Pointer<CgEngine> _h;
  Future<void> _queue = Future.value();
  bool _disposed = false;

  CadEngine._(this._h);

  static String get version => _takeStr(cgVersion());

  /// Motor mesajlarının dilini ayarlar (tr, en, de, ru, es).
  static void setLang(String code) {
    final p = code.toNativeUtf8();
    try {
      cgSetLang(p);
    } finally {
      malloc.free(p);
    }
  }

  /// Bayt dizisinden (DXF/DWG) çizim açar. Hata: [CadException].
  static Future<CadEngine> open(Uint8List bytes) async {
    final res = await _bg(_openBytes, bytes);
    if (res.$1 == 0) throw CadException(res.$2.isEmpty ? tr('Dosya açılamadı.') : res.$2);
    return CadEngine._(Pointer<CgEngine>.fromAddress(res.$1));
  }

  /// Boş yeni çizim.
  factory CadEngine.create() => CadEngine._(cgNew());

  Future<T> _serial<T>(FutureOr<T> Function() f) {
    final c = Completer<T>();
    _queue = _queue.then((_) async {
      if (_disposed) {
        c.completeError(CadException(tr('Çizim kapatıldı.')));
        return;
      }
      try {
        c.complete(await f());
      } catch (e, s) {
        c.completeError(e, s);
      }
    });
    return c.future;
  }

  /// Sahneyi arka planda üretip çözer.
  Future<Scene> scene() => _serial(() {
        final addr = _h.address;
        return _bg(_sceneAt, addr);
      });

  /// 3B tel kafes.
  Future<Wire3D> wire() => _serial(() {
        final addr = _h.address;
        return _bg(_wireAt, addr);
      });

  /// Seçili nesnelerin vurgulama segmentleri (x1,y1,x2,y2,...).
  Future<Float64List> selectionSegments() => _serial(() {
        final len = malloc<Size>();
        try {
          final p = cgSelectionSegments(_h, len);
          final b = _take(p, len.value);
          return Float64List.sublistView(b);
        } finally {
          malloc.free(len);
        }
      });

  /// JSON komut çalıştırır.
  Future<CommandResult> run(Map<String, dynamic> cmd) => _serial(() => runSync(cmd));

  CommandResult runSync(Map<String, dynamic> cmd) {
    final s = jsonEncode(cmd).toNativeUtf8();
    try {
      final r = _takeStr(cgCommand(_h, s));
      return CommandResult._(jsonDecode(r) as Map<String, dynamic>);
    } finally {
      malloc.free(s);
    }
  }

  /// AutoCAD 2000 DXF olarak kaydeder. Uyarılar ayrıca döner.
  Future<(Uint8List, List<String>)> saveDxf() => _serial(() {
        final addr = _h.address;
        return _bg(_saveAt, addr);
      });

  /// Belleği serbest bırakır.
  Future<void> dispose() => _serial(() {
        if (_disposed) return;
        _disposed = true;
        cgFree(_h);
        _h = nullptr;
      });
}

// Arka plan iş parçacığında çalışan gövdeler: yalnızca adres alır.

Scene _sceneAt(int addr) {
  final len = malloc<Size>();
  try {
    final p = cgScene(Pointer<CgEngine>.fromAddress(addr), len);
    return SceneDecoder.decode(_take(p, len.value));
  } finally {
    malloc.free(len);
  }
}

Wire3D _wireAt(int addr) {
  final len = malloc<Size>();
  try {
    final p = cgWire(Pointer<CgEngine>.fromAddress(addr), len);
    return Wire3D.decode(_take(p, len.value));
  } finally {
    malloc.free(len);
  }
}

(Uint8List, List<String>) _saveAt(int addr) {
  final len = malloc<Size>();
  final warn = malloc<Pointer<Utf8>>();
  warn.value = nullptr;
  try {
    final p = cgSaveDxf(Pointer<CgEngine>.fromAddress(addr), len, warn);
    final data = _take(p, len.value);
    final w = _takeStr(warn.value);
    final list = w.isEmpty ? <String>[] : [for (final x in jsonDecode(w) as List) x.toString()];
    if (data.isEmpty) throw CadException(list.isNotEmpty ? list.first : tr('Kaydedilemedi.'));
    return (data, list);
  } finally {
    malloc.free(len);
    malloc.free(warn);
  }
}

(int, String) _openBytes(Uint8List bytes) {
  final buf = malloc<Uint8>(bytes.length);
  final err = malloc<Pointer<Utf8>>();
  err.value = nullptr;
  try {
    buf.asTypedList(bytes.length).setAll(0, bytes);
    final h = cgOpen(buf, bytes.length, err);
    if (h == nullptr) return (0, _takeStr(err.value));
    return (h.address, '');
  } finally {
    malloc.free(buf);
    malloc.free(err);
  }
}

/// Arka planda çalıştırır; kapanış burada oluşturulur ki CadEngine
/// nesnesi iş parçacığına kopyalanmaya çalışılmasın.
Future<R> _bg<A, R>(R Function(A) f, A arg) => Isolate.run(() => f(arg));
