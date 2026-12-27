import 'package:flutter/services.dart';
import 'package:material_ui/material_ui.dart';

import '../config.dart';
import 'theme.dart';
import '../l10n/i18n.dart';

enum LegalPage { privacy, support }

class LegalScreen extends StatelessWidget {
  final LegalPage page;
  const LegalScreen({super.key, required this.page});

  static const _privacy = // l10n
      '''
CADGo gizlilik politikası

Toplanan veriler
CADGo hiçbir kişisel veri toplamaz, hesap oluşturmanızı istemez ve reklam içermez. Uygulamada analiz veya takip aracı bulunmaz.

Çizimleriniz
Açtığınız ve oluşturduğunuz çizimler yalnızca cihazınızda, uygulamanın kendi klasöründe saklanır. Dosya listesi ve proje bilgileri (ad, boyut, tarih, favori) cihazdaki yerel bir SQLite veritabanında tutulur. Bu veriler hiçbir sunucuya gönderilmez. Uygulamayı sildiğinizde bu veriler de silinir.

Dosya erişimi
Uygulama yalnızca sizin seçtiğiniz dosyalara erişir. Dışa aktarma işleminde dosya, sizin seçtiğiniz konuma yazılır.

Abonelikler
Pro abonelik satın alma işlemleri Google Play veya App Store tarafından yürütülür. Ödeme bilgileriniz CADGo ile paylaşılmaz; uygulama yalnızca mağazadan aboneliğinizin etkin olup olmadığı bilgisini alır.

İnternet bağlantısı
Uygulama, yalnızca mağaza abonelik bilgisi için cihazın mağaza hizmetiyle iletişim kurar. Çizimleriniz internete gönderilmez.

Çocuklar
Uygulama çocuklardan bilerek veri toplamaz.

Değişiklikler
Bu politika değişirse güncel sürüm uygulamada ve mağaza sayfasında yayımlanır.
''';

  @override
  Widget build(BuildContext context) {
    final privacy = page == LegalPage.privacy;
    return Scaffold(
      appBar: AppBar(title: Text(privacy ? tr('Gizlilik politikası') : tr('Destek'))),
      body: ListView(padding: const EdgeInsets.all(20), children: [
        if (privacy) ...[
          Text(tr(_privacy), style: TextStyle(height: 1.5, fontSize: 14.5)),
          if (AppConfig.privacyUrl.isNotEmpty) ...[
            const SizedBox(height: 12),
            SelectableText(AppConfig.privacyUrl, style: const TextStyle(color: CG.cyan)),
          ],
        ] else ...[
          Text(tr('Yardım ve geri bildirim'), style: TextStyle(fontSize: 20, fontWeight: FontWeight.w700)),
          const SizedBox(height: 12),
          Text(
            tr('Bir dosya açılmıyorsa veya hatalı görünüyorsa, lütfen dosyanın hangi programla ve hangi sürümde kaydedildiğini belirterek bize yazın. Desteklenmeyen özellikler uygulamada açıkça "desteklenmiyor" olarak bildirilir.'),
            style: const TextStyle(height: 1.5, color: CG.textDim),
          ),
          const SizedBox(height: 20),
          Card(
            child: ListTile(
              leading: const Icon(Icons.mail_outline, color: CG.cyan),
              title: Text(tr('E-posta')),
              subtitle: Text(AppConfig.supportEmail.isEmpty ? tr('Henüz tanımlanmadı') : AppConfig.supportEmail),
              trailing: AppConfig.supportEmail.isEmpty ? null : const Icon(Icons.copy, size: 18),
              onTap: AppConfig.supportEmail.isEmpty
                  ? null
                  : () {
                      Clipboard.setData(const ClipboardData(text: AppConfig.supportEmail));
                      showMessage(context, tr('Adres kopyalandı'));
                    },
            ),
          ),
          const SizedBox(height: 20),
          Text(tr('Desteklenen biçimler'), style: TextStyle(fontSize: 16, fontWeight: FontWeight.w700)),
          const SizedBox(height: 8),
          Text(
            [
              tr('• DXF (ASCII, R12–2018): açma ve kaydetme'),
              tr('• DXF ikili (binary): desteklenmiyor'),
              tr('• DWG açma: AutoCAD 2000, 2004, 2010, 2013 ve 2018 biçimleri'),
              tr('• DWG 2007–2009 (AC1021) ve R14 ve öncesi: henüz açılamıyor'),
              tr('• DWG kaydetme: henüz yok; DWG çizimler DXF olarak kaydedilir'),
              tr('• Çizilemeyen nesneler (3B katı, bölge, çok satırlı kılavuz vb.) açılışta listelenir'),
            ].join('\n'),
            style: const TextStyle(height: 1.6, color: CG.textDim),
          ),
        ],
      ]),
    );
  }
}
