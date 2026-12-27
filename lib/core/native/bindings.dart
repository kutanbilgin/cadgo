// Rust çekirdeğinin (rust/src/ffi.rs) C arayüzü.
// Kütüphane, hook/build.dart tarafından derlenip bu dosyaya bağlanır.
import 'dart:ffi';

import 'package:ffi/ffi.dart';

final class CgEngine extends Opaque {}

@Native<Pointer<Utf8> Function()>(symbol: 'cg_version')
external Pointer<Utf8> cgVersion();

@Native<Void Function(Pointer<Utf8>)>(symbol: 'cg_set_lang')
external void cgSetLang(Pointer<Utf8> code);

@Native<Void Function(Pointer<Utf8>)>(symbol: 'cg_string_free')
external void cgStringFree(Pointer<Utf8> s);

@Native<Void Function(Pointer<Uint8>, Size)>(symbol: 'cg_bytes_free')
external void cgBytesFree(Pointer<Uint8> p, int len);

@Native<Pointer<CgEngine> Function(Pointer<Uint8>, Size, Pointer<Pointer<Utf8>>)>(
    symbol: 'cg_open')
external Pointer<CgEngine> cgOpen(Pointer<Uint8> data, int len, Pointer<Pointer<Utf8>> err);

@Native<Pointer<CgEngine> Function()>(symbol: 'cg_new')
external Pointer<CgEngine> cgNew();

@Native<Void Function(Pointer<CgEngine>)>(symbol: 'cg_free')
external void cgFree(Pointer<CgEngine> h);

@Native<Pointer<Uint8> Function(Pointer<CgEngine>, Pointer<Size>)>(symbol: 'cg_scene')
external Pointer<Uint8> cgScene(Pointer<CgEngine> h, Pointer<Size> outLen);

@Native<Pointer<Uint8> Function(Pointer<CgEngine>, Pointer<Size>)>(symbol: 'cg_wire')
external Pointer<Uint8> cgWire(Pointer<CgEngine> h, Pointer<Size> outLen);

@Native<Pointer<Uint8> Function(Pointer<CgEngine>, Pointer<Size>)>(
    symbol: 'cg_selection_segments')
external Pointer<Uint8> cgSelectionSegments(Pointer<CgEngine> h, Pointer<Size> outLen);

@Native<Pointer<Uint8> Function(Pointer<CgEngine>, Pointer<Size>, Pointer<Pointer<Utf8>>)>(
    symbol: 'cg_save_dxf')
external Pointer<Uint8> cgSaveDxf(
    Pointer<CgEngine> h, Pointer<Size> outLen, Pointer<Pointer<Utf8>> warnings);

@Native<Pointer<Utf8> Function(Pointer<CgEngine>, Pointer<Utf8>)>(symbol: 'cg_command')
external Pointer<Utf8> cgCommand(Pointer<CgEngine> h, Pointer<Utf8> cmd);
