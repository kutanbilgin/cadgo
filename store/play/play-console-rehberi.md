# CadGo — Google Play'de yayın rehberi

Sıra önemlidir: abonelik ürünleri, Play'e en az bir AAB yüklenmeden tanımlanamaz.

## 0. Yükleme anahtarını GitHub'a ekle (bir kez)

GitHub → kutanbilgin/cadgo → Settings → Secrets and variables → Actions →
**New repository secret**. Dört gizli değişken eklenir (değerler sana ayrıca
gönderilen `CadGo-yukleme-anahtari` dosyalarında):

| Ad | Değer |
|---|---|
| `CADGO_KEYSTORE_BASE64` | `keystore-base64.txt` dosyasının tüm içeriği |
| `CADGO_KEYSTORE_PASSWORD` | şifre |
| `CADGO_KEY_PASSWORD` | aynı şifre |
| `CADGO_KEY_ALIAS` | `cadgo-upload` |

Sonra Actions sekmesinden derlemeyi yeniden çalıştır (veya yeni bir gönderim
bekle). Releases → "test-apk" altında artık `.aab` dosyası da olur; bu dosya
Play'e yüklenir.

> Not: Bundan sonraki test APK'ları da bu anahtarla imzalanır. Telefondaki eski
> test sürümünü bir kez kaldırıp yenisini kurman gerekir (imza değiştiği için).

## 1. Uygulamayı oluştur

Play Console → **Uygulama oluştur**
- Uygulama adı: `CadGo: DWG & DXF Görüntüleyici`
- Varsayılan dil: Türkçe – tr-TR
- Uygulama veya oyun: **Uygulama**
- Ücretsiz veya ücretli: **Ücretsiz** (abonelik uygulama içi satın alma olarak eklenir)
- Beyanlar: geliştirici programı politikaları ve ABD ihracat yasaları kutuları

## 2. Uygulama içeriği (Politika → Uygulama içeriği)

| Bölüm | Cevap |
|---|---|
| Gizlilik politikası | Gizlilik sayfasının web adresi (`store/gizlilik-politikasi.html` yayınlandıktan sonra) |
| Reklamlar | **Hayır**, uygulamam reklam içermiyor |
| Uygulama erişimi | **Tüm işlevler özel erişim gerektirmeden kullanılabilir** (giriş yok; Pro mağaza aboneliğiyle açılır) |
| İçerik derecelendirmesi | Kategori: **Yardımcı program, verimlilik, iletişim veya diğer**; şiddet, cinsellik, kumar vb. tüm sorulara **Hayır**. Kullanıcılar arası etkileşim / içerik paylaşımı: **Hayır**. Sonuç: 3+ / Herkes |
| Hedef kitle | **18 ve üzeri** (çocuklara yönelik değil; daha genç yaş grubu seçmek ek aile politikası şartları getirir) |
| Haber uygulaması | Hayır |
| Veri güvenliği | Aşağıdaki bölüm |
| Kamu kurumu uygulaması | Hayır |
| Finansal özellikler | Hiçbiri |
| Sağlık | Hayır |

### Veri güvenliği formu

- Uygulamanız, gerekli kullanıcı veri türlerinden herhangi birini topluyor veya paylaşıyor mu? → **Hayır**
- (Form "Hayır" ile kısa biter.) Gerekçe: çizimler ve proje listesi yalnızca
  cihazda kalır, sunucu yoktur, analiz/çökme raporlama yoktur. Abonelik ödemesini
  Google Play işler; geliştirici ödeme verisi almaz.

## 3. Mağaza girişi (Büyüme → Mağazada görünme → Ana mağaza girişi)

Metinler: `store/play/magaza-metinleri.md`
- Uygulama simgesi: `store/play/icon-512.png`
- Öne çıkan görsel: `store/play/feature-graphic-1024x500.png`
- Telefon ekran görüntüleri: `store/play/screenshots/` (6 adet, 1080×1920)
- İletişim e-postası: destek adresi
- Kategori: Verimlilik

## 4. İlk yükleme: dahili test

Test ve yayınla → Test → **Dahili test** → Yeni sürüm oluştur
1. "Play Uygulama İmzalama" sorulursa **Google tarafından oluşturulan anahtarı** kabul et
   (bizim anahtarımız yalnızca yükleme anahtarıdır).
2. Releases → test-apk'deki `cadgo-N.aab` dosyasını yükle.
3. Sürüm notu: "İlk test sürümü".
4. Testçiler: kendi Google hesabını içeren bir e-posta listesi oluştur.
5. Davet bağlantısıyla uygulamayı telefona Play'den kur.

## 5. Abonelikler (Para kazanma → Ürünler → Abonelikler)

Önce Ödeme profili (satıcı hesabı) tamamlanmalı. Ürün kimlikleri uygulamadakiyle
**birebir aynı** olmalı:

| Ürün kimliği | Temel plan | Süre | Fiyat (öneri; sen karar ver) |
|---|---|---|---|
| `cadgo_pro_monthly` | `aylik` | 1 ay, otomatik yenilenen | ₺199 |
| `cadgo_pro_yearly` | `yillik` | 1 yıl, otomatik yenilenen | ₺1.990 |

Her temel planı **Etkinleştir**. Satın almayı para ödemeden denemek için:
Ayarlar → **Lisans testi** → kendi Google hesabını ekle.

## 6. Kapalı test (kişisel hesaplar için zorunlu)

2023 Kasım sonrası açılmış **kişisel** geliştirici hesaplarında, üretime
geçmeden önce kapalı testte en az **12 testçinin 14 gün** boyunca katılımı
istenir (kuruluş hesaplarında bu şart yok). Güncel şartı Play Console
"Üretime erişim" sayfası gösterir.

Test → **Kapalı test** → yeni kanal → aynı AAB → testçi e-posta listesi (12+ kişi).
Testçiler davet bağlantısından "Test kullanıcısı ol" demeli ve uygulamayı kurmalı.

## 7. Üretim

14 gün dolunca Kontrol paneli → **Üretime erişim için başvur**. Onaydan sonra
Üretim → yeni sürüm → aynı veya daha yeni AAB → incelemeye gönder.
