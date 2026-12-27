# CadGo

Android ve iOS için DWG/DXF görüntüleyici ve düzenleyici. Reklamsız, buluta bağlı
değil, tamamen cihaz üzerinde çalışır. Çizim motoru sıfırdan yazılmıştır; ücretli
ya da GPL lisanslı CAD kütüphanesi kullanılmaz.

## Durum

| Aşama | İçerik | Durum |
|---|---|---|
| 1 | Motor temeli: DXF okuma, çizim motoru, katmanlar, bloklar, tarama, ölçü, metin | ✅ |
| 2 | Kendi DWG okuyucumuz (R2000 → R2018) | ⏳ sıradaki |
| 3 | Araçlar: nesneye yapışmalı ölçüm, nesne bilgisi, koordinat | 🔸 basit ölçüm var |
| 4 | Düzenleme: çizme, taşıma, kopyalama, silme, geri al, kaydet | — |
| 5 | PDF/görsel dışa aktarma, yerleşimler (layout), dil seçenekleri | — |

## Mimari

```
lib/
  core/                 Formattan bağımsız CAD motoru (saf Dart, Flutter'a bağlı değil)
    geometry/           Vektör, matris, OCS, yay/elips/NURBS/bulge hesapları
    model/              Nesne modeli (Entity), belge, katman, blok, ACI renkleri
    io/dxf/             DXF okuyucu
    io/                 Kod sayfası çözümü (ANSI_1254 Türkçe dahil)
    scene/              Modeli çizilebilir sahneye çeviren motor
  viewer/               Tuval (CustomPainter), dokunmatik gezinme
  ui/                   Ekranlar
  services/             Dosya yükleme, son açılanlar
tool/gen_sample.py      Örnek çizim üreticisi (geliştirme aracı, ezdxf gerekir)
```

Sahne motoru büyük çizimler için tasarlandı: geometri ekran döşemelerine (tile)
bölünür, yalnızca görünen parçalar çizilir, koordinatlar hassasiyet kaybı olmasın
diye her parçanın kendi merkezine göre saklanır, okuma ayrı bir iş parçacığında yapılır.

## Geliştirme

```bash
flutter pub get
flutter test
flutter run
```

## Derleme (Mac gerekmez)

`.github/workflows/build.yml`:

- **Android:** `main` dalına her gönderimde test edilir ve APK üretilir.
  GitHub > Actions > son çalışma > *Artifacts* > `cadgo-android-apk`.
- **iOS:** Actions > Derleme > *Run workflow* ile elle başlatılır, imzasız IPA üretir.
  App Store / TestFlight için Apple Developer hesabı ve imzalama ayarları gerekir.
