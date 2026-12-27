import 'dart:async';

import 'package:flutter/foundation.dart';
import 'package:in_app_purchase/in_app_purchase.dart';
import 'package:shared_preferences/shared_preferences.dart';

/// Pro özellikleri. Ücretsiz sürümde görüntüleme, temel çizim ve
/// düzenleme, ölçüm, katman görünürlüğü ve cihaza kaydetme vardır.
enum ProFeature {
  view3d('3B görüntüleme'),
  advancedEdit('Döndür, ölçekle, aynala'),
  dimension('Ölçülendirme'),
  editProps('Özellik düzenleme'),
  layerManage('Katman yönetimi (ekle, kilitle, renk)'),
  export('Dışa aktarma (cihaz dışına DXF)');

  final String label;
  const ProFeature(this.label);
}

/// Mağaza içi abonelik yönetimi.
///
/// Sunucu olmadığı için satın alma doğrulaması mağazanın cihazdaki
/// kaydına dayanır; abonelik durumu her açılışta mağazadan geri
/// yüklenerek güncellenir.
class ProService extends ChangeNotifier {
  static final ProService instance = ProService._();
  ProService._();

  static const monthlyId = 'cadgo_pro_monthly';
  static const yearlyId = 'cadgo_pro_yearly';
  static const ids = {monthlyId, yearlyId};

  /// Mağaza fiyatı alınamazsa gösterilecek liste fiyatları.
  static const fallbackMonthly = '₺199';
  static const fallbackYearly = '₺1.990';

  bool _isPro = false;
  bool _debugPro = false;
  bool available = false;
  bool loading = false;
  String? storeError;
  String? activeProduct;
  final Map<String, ProductDetails> products = {};
  StreamSubscription<List<PurchaseDetails>>? _sub;
  SharedPreferences? _prefs;
  bool _sawActive = false;

  bool get isPro => _isPro || _debugPro;
  bool get debugPro => _debugPro;

  bool has(ProFeature f) => isPro;

  String priceOf(String id) =>
      products[id]?.price ?? (id == monthlyId ? fallbackMonthly : fallbackYearly);

  Future<void> init() async {
    _prefs = await SharedPreferences.getInstance();
    _isPro = _prefs!.getBool('pro_active') ?? false;
    activeProduct = _prefs!.getString('pro_product');
    if (kDebugMode) _debugPro = _prefs!.getBool('pro_debug') ?? false;
    try {
      final iap = InAppPurchase.instance;
      available = await iap.isAvailable();
      if (!available) {
        storeError = 'Mağaza bu cihazda kullanılamıyor.';
        notifyListeners();
        return;
      }
      _sub = iap.purchaseStream.listen(_onPurchases, onError: (Object e) {
        storeError = 'Satın alma hatası: $e';
        notifyListeners();
      });
      final r = await iap.queryProductDetails(ids);
      for (final p in r.productDetails) {
        products[p.id] = p;
      }
      if (r.error != null) storeError = r.error!.message;
      if (r.notFoundIDs.isNotEmpty && products.isEmpty) {
        storeError = 'Abonelik ürünleri mağazada henüz tanımlı değil.';
      }
      // Var olan aboneliği mağazadan doğrula: geri yüklemede etkin
      // abonelik gelmezse (süresi bitmiş/iptal) Pro kapatılır.
      _sawActive = false;
      await iap.restorePurchases();
      Future.delayed(const Duration(seconds: 8), () {
        if (!_sawActive && _isPro && products.isNotEmpty) _setPro(false);
      });
    } catch (e) {
      available = false;
      storeError = 'Mağaza bu platformda desteklenmiyor.';
    }
    notifyListeners();
  }

  Future<void> _setPro(bool v, [String? product]) async {
    _isPro = v;
    activeProduct = v ? product : null;
    await _prefs?.setBool('pro_active', v);
    if (product != null && v) {
      await _prefs?.setString('pro_product', product);
    } else {
      await _prefs?.remove('pro_product');
    }
    notifyListeners();
  }

  Future<void> _onPurchases(List<PurchaseDetails> list) async {
    var restoredAny = false;
    for (final p in list) {
      if (!ids.contains(p.productID)) continue;
      switch (p.status) {
        case PurchaseStatus.purchased:
        case PurchaseStatus.restored:
          restoredAny = true;
          _sawActive = true;
          await _setPro(true, p.productID);
          break;
        case PurchaseStatus.error:
          storeError = p.error?.message ?? 'Satın alma tamamlanamadı.';
          break;
        case PurchaseStatus.canceled:
          storeError = null;
          break;
        case PurchaseStatus.pending:
          break;
      }
      if (p.pendingCompletePurchase) {
        await InAppPurchase.instance.completePurchase(p);
      }
    }
    if (restoredAny) storeError = null;
    loading = false;
    notifyListeners();
  }

  /// Abonelik satın alma akışını başlatır. Hata metni döner (yoksa null).
  Future<String?> buy(String productId) async {
    if (!available) return storeError ?? 'Mağaza bu cihazda kullanılamıyor.';
    final p = products[productId];
    if (p == null) return 'Bu abonelik ürünü mağazada bulunamadı.';
    loading = true;
    storeError = null;
    notifyListeners();
    try {
      final ok = await InAppPurchase.instance.buyNonConsumable(purchaseParam: PurchaseParam(productDetails: p));
      if (!ok) {
        loading = false;
        notifyListeners();
        return 'Satın alma başlatılamadı.';
      }
      return null;
    } catch (e) {
      loading = false;
      notifyListeners();
      return 'Satın alma başlatılamadı: $e';
    }
  }

  Future<String?> restore() async {
    if (!available) return storeError ?? 'Mağaza bu cihazda kullanılamıyor.';
    try {
      await InAppPurchase.instance.restorePurchases();
      return null;
    } catch (e) {
      return 'Geri yükleme başarısız: $e';
    }
  }

  /// Yalnızca geliştirme sürümünde: Pro özelliklerini mağazasız denemek için.
  Future<void> setDebugPro(bool v) async {
    if (!kDebugMode) return;
    _debugPro = v;
    await _prefs?.setBool('pro_debug', v);
    notifyListeners();
  }

  @override
  void dispose() {
    _sub?.cancel();
    super.dispose();
  }
}
