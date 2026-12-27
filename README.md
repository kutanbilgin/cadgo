# CADGo

Android ve iOS için mobil CAD uygulaması: DWG/DXF çizimlerini açma, çizme, düzenleme,
3B görüntüleme ve cihazda saklama. Reklam yok, bulut yok, ücretli SDK yok.

## Mimari

```
rust/            Kendi CAD çekirdeğimiz (Rust, harici CAD kütüphanesi yok)
  src/model.rs       Düzenlenebilir çizim modeli (katman, blok, nesne)
  src/dxf_read.rs    DXF okuyucu (R12–2018, ASCII; kod sayfaları, Unicode)
  src/dxf_write.rs   DXF yazıcı (AutoCAD 2000 / AC1015)
  src/scene.rs       Çizim sahnesi: çizgi tipleri, taramalar, metin, bloklar
  src/edit.rs        Komutlar, geri al/yinele, seçim, nesne yakalama
  src/transform.rs   Taşı / döndür / ölçekle / aynala
  src/props.rs       Nesne özellikleri (oku / düzenle)
  src/view3d.rs      3B tel kafes (Z, kalınlık, 3B yüz, ağ)
  src/ffi.rs         Flutter'a C arayüzü
hook/build.dart  Rust çekirdeğini her platform için derler (native_toolchain_rust)
lib/
  core/native/       Rust köprüsü (dart:ffi @Native)
  viewer/            Çizim tuvali (yakınlaştırma, kaydırma, önizleme)
  ui/                Ana Sayfa, Dosyalar, Araçlar, Ayarlar, Düzenleyici, 3B
  services/          SQLite proje deposu, ayarlar, Pro abonelik
```

## Özellikler ve durum

| Özellik | Durum |
|---|---|
| DXF açma (ASCII R12–2018) | Çalışıyor |
| DXF kaydetme (AC1015) | Çalışıyor; ezdxf denetiminden hatasız geçer |
| İkili (binary) DXF | Desteklenmiyor (açıkça bildirilir) |
| DWG açma (AutoCAD 2000, 2004, 2010, 2013, 2018) | Çalışıyor; kendi okuyucumuz (`rust/src/dwg`), harici kütüphane yok |
| DWG 2007–2009 (AC1021), R14 ve öncesi | Henüz yok; açıkça bildirilir |
| DWG kaydetme | Henüz yok; DWG kaynaklar DXF olarak kaydedilir |
| Çizim: çizgi, poliçizgi, daire, yay, dikdörtgen, metin, ölçü | Çalışıyor |
| Düzenleme: seç, taşı, kopyala, sil, döndür, ölçekle, aynala | Çalışıyor |
| Geri al / yinele | Çalışıyor |
| Katmanlar: görünürlük, kilit, geçerli katman, renk, ekle | Çalışıyor |
| Nesne özellikleri okuma/düzenleme | Çalışıyor |
| 3B görünüm | Çalışıyor (tel kafes) |
| Yerel projeler (SQLite), arama, filtre, sıralama, favoriler | Çalışıyor |

## CADGo Pro

| Ürün kimliği | Tür | Liste fiyatı |
|---|---|---|
| `cadgo_pro_monthly` | Otomatik yenilenen abonelik (1 ay) | ₺199 |
| `cadgo_pro_yearly` | Otomatik yenilenen abonelik (1 yıl) | ₺1.990 |

Bu iki ürün Google Play Console ve App Store Connect'te aynı kimliklerle
tanımlanmalıdır. Uygulama gerçek fiyatı mağazadan okur.

- **Ücretsiz:** açma/görüntüleme, yakınlaştırma, ölçüm ve ölçülendirme, temel çizim, seç/taşı/kopyala/sil,
  geri al, katman görünürlüğü, cihaza kaydetme.
- **Pro:** 3B görünüm, döndür/ölçekle/aynala, özellik düzenleme,
  katman yönetimi (ekle, kilitle, renk), cihaz dışına dışa aktarma.

## Geliştirme

Gerekenler: Flutter 3.50+, rustup (sürüm `rust/rust-toolchain.toml` içinde sabitli).

```bash
cd rust && cargo test        # çekirdek testleri
flutter test                 # Rust köprüsü dahil uygulama testleri
flutter run                  # Rust çekirdeği otomatik derlenir
```

Örnek çizim: `tool/gen_sample.py` (ezdxf) ile üretilir.

## Mağaza yayını öncesi yapılacaklar

1. **Android imza:** bir yükleme anahtarı oluşturun ve `android/key.properties` dosyasına
   (`storeFile`, `storePassword`, `keyAlias`, `keyPassword`) yazın, ya da CI için
   `CADGO_KEYSTORE_BASE64`, `CADGO_KEYSTORE_PASSWORD`, `CADGO_KEY_ALIAS`,
   `CADGO_KEY_PASSWORD` gizli değişkenlerini tanımlayın. Anahtar yoksa CI paketi
   hata ayıklama anahtarıyla imzalar ve bu paket mağazaya yüklenemez.
2. **iOS imza:** Apple Developer hesabı, `com.cadgo.app` paket kimliği ve dağıtım sertifikası.
   Mac olmadan imzalı derleme için CI'a sertifika ve profil eklenmelidir.
3. `lib/config.dart` içindeki destek e-postası ve gizlilik politikası adresini doldurun.
4. Abonelik ürünlerini iki mağazada da tanımlayın.
5. DWG açmayı her iki platformda kendi gerçek proje dosyalarınızla doğrulayın.

## CI

`.github/workflows/build.yml`: her `main` gönderiminde Rust testleri, analiz, Flutter
testleri, APK ve AAB. iOS (imzasız) derleme elle başlatılır.
