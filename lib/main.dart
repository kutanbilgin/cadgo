import 'package:flutter/foundation.dart';
import 'package:material_ui/material_ui.dart';

import 'services/pro.dart';
import 'services/project_store.dart';
import 'services/settings.dart';
import 'ui/tabs/files_tab.dart';
import 'ui/tabs/home_tab.dart';
import 'ui/tabs/settings_tab.dart';
import 'ui/tabs/tools_tab.dart';
import 'ui/theme.dart';
import 'core/native/cad_engine.dart';
import 'l10n/i18n.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  _registerLicenses();
  I18n.onChange = CadEngine.setLang;
  await AppSettings.instance.load();
  await ProjectStore.instance.init();
  // Mağaza başlatması açılışı geciktirmesin
  ProService.instance.init();
  runApp(const CadGoApp());
}

void _registerLicenses() {
  LicenseRegistry.addLicense(() async* {
    yield const LicenseEntryWithLineBreaks(['serde', 'serde_json (Rust)'], '''
Copyright (c) David Tolnay and serde contributors.
Licensed under either of Apache License, Version 2.0 or MIT license, at your option.

Permission is hereby granted, free of charge, to any person obtaining a copy of this software
and associated documentation files (the "Software"), to deal in the Software without restriction,
including without limitation the rights to use, copy, modify, merge, publish, distribute,
sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or
substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED.''');
  });
}

class CadGoApp extends StatelessWidget {
  const CadGoApp({super.key});

  @override
  Widget build(BuildContext context) {
    // Dil değişince tüm ağaç yeni dille yeniden kurulur.
    return ListenableBuilder(
      listenable: AppSettings.instance,
      builder: (context, _) => MaterialApp(
        key: ValueKey(I18n.lang),
        title: 'CADGo',
        debugShowCheckedModeBanner: false,
        theme: CG.theme(),
        darkTheme: CG.theme(),
        themeMode: ThemeMode.dark,
        home: const AppShell(),
      ),
    );
  }
}

class AppShell extends StatefulWidget {
  const AppShell({super.key});

  @override
  State<AppShell> createState() => _AppShellState();
}

class _AppShellState extends State<AppShell> {
  int _index = 0;

  @override
  Widget build(BuildContext context) {
    final pages = [
      HomeTab(onSeeAll: () => setState(() => _index = 1)),
      const FilesTab(),
      const ToolsTab(),
      const SettingsTab(),
    ];
    return Scaffold(
      body: IndexedStack(index: _index, children: pages),
      bottomNavigationBar: Container(
        decoration: const BoxDecoration(border: Border(top: BorderSide(color: CG.border))),
        child: NavigationBar(
          selectedIndex: _index,
          onDestinationSelected: (i) => setState(() => _index = i),
          backgroundColor: CG.surface,
          indicatorColor: CG.cyan.withValues(alpha: 0.16),
          height: 68,
          labelBehavior: NavigationDestinationLabelBehavior.alwaysShow,
          destinations: [
            NavigationDestination(
                icon: Icon(Icons.home_outlined), selectedIcon: Icon(Icons.home, color: CG.cyan), label: tr('Ana Sayfa')),
            NavigationDestination(
                icon: Icon(Icons.folder_outlined), selectedIcon: Icon(Icons.folder, color: CG.cyan), label: tr('Dosyalar')),
            NavigationDestination(
                icon: Icon(Icons.handyman_outlined), selectedIcon: Icon(Icons.handyman, color: CG.cyan), label: tr('Araçlar')),
            NavigationDestination(
                icon: Icon(Icons.settings_outlined), selectedIcon: Icon(Icons.settings, color: CG.cyan), label: tr('Ayarlar')),
          ],
        ),
      ),
    );
  }
}
