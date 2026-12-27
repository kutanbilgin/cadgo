import 'package:hooks/hooks.dart';
import 'package:native_toolchain_rust/native_toolchain_rust.dart';

/// CadGo Rust çekirdeğini (rust/) her platform için derler.
void main(List<String> args) async {
  await build(args, (input, output) async {
    await RustBuilder(
      assetName: 'core/native/bindings.dart',
    ).run(input: input, output: output);
  });
}
