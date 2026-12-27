# Uygulama metinleri: (tr, en, de, ru, es). {0}, {1}… = değişken kısım.
# l10n/app.tsv bu dosyadan üretilir: python3 tool/app_strings.py
A = [
# --- genel / motor köprüsü
("Dosya açılamadı.","Could not open the file.","Datei konnte nicht geöffnet werden.","Не удалось открыть файл.","No se pudo abrir el archivo."),
("Çizim kapatıldı.","The drawing was closed.","Die Zeichnung wurde geschlossen.","Чертёж закрыт.","El dibujo se cerró."),
("Kaydedilemedi.","Could not save.","Speichern fehlgeschlagen.","Не удалось сохранить.","No se pudo guardar."),
("Geçersiz sahne verisi","Invalid scene data","Ungültige Szenendaten","Недопустимые данные сцены","Datos de escena no válidos"),
("Geçersiz 3B verisi","Invalid 3D data","Ungültige 3D-Daten","Недопустимые 3D-данные","Datos 3D no válidos"),
("{0} nesne seçili","{0} objects selected","{0} Objekte ausgewählt","Выбрано объектов: {0}","{0} objetos seleccionados"),
("Ana Sayfa","Home","Start","Главная","Inicio"),
("Dosyalar","Files","Dateien","Файлы","Archivos"),
("Araçlar","Tools","Werkzeuge","Инструменты","Herramientas"),
("Ayarlar","Settings","Einstellungen","Настройки","Ajustes"),
# --- mağaza
("Mağaza bu cihazda kullanılamıyor.","The store is not available on this device.","Der Store ist auf diesem Gerät nicht verfügbar.","Магазин недоступен на этом устройстве.","La tienda no está disponible en este dispositivo."),
("Satın alma hatası: {0}","Purchase error: {0}","Kauffehler: {0}","Ошибка покупки: {0}","Error de compra: {0}"),
("Abonelik ürünleri mağazada henüz tanımlı değil.","Subscription products are not set up in the store yet.","Abo-Produkte sind im Store noch nicht eingerichtet.","Подписки ещё не настроены в магазине.","Los productos de suscripción aún no están configurados en la tienda."),
("Mağaza bu platformda desteklenmiyor.","The store is not supported on this platform.","Der Store wird auf dieser Plattform nicht unterstützt.","Магазин не поддерживается на этой платформе.","La tienda no es compatible con esta plataforma."),
("Satın alma tamamlanamadı.","The purchase could not be completed.","Der Kauf konnte nicht abgeschlossen werden.","Не удалось завершить покупку.","No se pudo completar la compra."),
("Bu abonelik ürünü mağazada bulunamadı.","This subscription was not found in the store.","Dieses Abo wurde im Store nicht gefunden.","Эта подписка не найдена в магазине.","No se encontró esta suscripción en la tienda."),
("Satın alma başlatılamadı.","Could not start the purchase.","Der Kauf konnte nicht gestartet werden.","Не удалось начать покупку.","No se pudo iniciar la compra."),
("Satın alma başlatılamadı: {0}","Could not start the purchase: {0}","Der Kauf konnte nicht gestartet werden: {0}","Не удалось начать покупку: {0}","No se pudo iniciar la compra: {0}"),
("Geri yükleme başarısız: {0}","Restore failed: {0}","Wiederherstellung fehlgeschlagen: {0}","Не удалось восстановить: {0}","Error al restaurar: {0}"),
# --- Pro özellikleri
("3B görüntüleme","3D viewing","3D-Ansicht","3D-просмотр","Visualización 3D"),
("Döndür, ölçekle, aynala","Rotate, scale, mirror","Drehen, skalieren, spiegeln","Поворот, масштаб, зеркало","Girar, escalar, simetría"),
("Özellik düzenleme","Property editing","Eigenschaften bearbeiten","Редактирование свойств","Edición de propiedades"),
("Katman yönetimi (ekle, kilitle, renk)","Layer management (add, lock, color)","Layerverwaltung (hinzufügen, sperren, Farbe)","Управление слоями (добавление, блокировка, цвет)","Gestión de capas (añadir, bloquear, color)"),
("Dışa aktarma (cihaz dışına DXF)","Export (DXF outside the device)","Export (DXF außerhalb des Geräts)","Экспорт (DXF за пределы устройства)","Exportar (DXF fuera del dispositivo)"),
# --- sıralama / proje
("Ad (A-Z)","Name (A-Z)","Name (A-Z)","Имя (А-Я)","Nombre (A-Z)"),
("Ad (Z-A)","Name (Z-A)","Name (Z-A)","Имя (Я-А)","Nombre (Z-A)"),
("Son değişiklik","Last modified","Zuletzt geändert","Последнее изменение","Última modificación"),
("Boyut","Size","Größe","Размер","Tamaño"),
("{0} kopya","{0} copy","{0} Kopie","{0} копия","{0} copia"),
# --- birimler
("Milimetre","Millimeters","Millimeter","Миллиметры","Milímetros"),
("Santimetre","Centimeters","Zentimeter","Сантиметры","Centímetros"),
("Metre","Meters","Meter","Метры","Metros"),
("İnç","Inches","Zoll","Дюймы","Pulgadas"),
("Fit","Feet","Fuß","Футы","Pies"),
# --- editör
("{0} uyarı: {1}","{0} warnings: {1}","{0} Warnungen: {1}","Предупреждений: {0}: {1}","{0} avisos: {1}"),
("İşlem başarısız.","Operation failed.","Vorgang fehlgeschlagen.","Операция не выполнена.","La operación falló."),
("Önce düzenlenecek nesneleri seçin.","Select the objects to edit first.","Wählen Sie zuerst die zu bearbeitenden Objekte aus.","Сначала выберите объекты для редактирования.","Seleccione primero los objetos que desea editar."),
("Nesne seçmek için dokunun","Tap to select objects","Tippen, um Objekte auszuwählen","Коснитесь, чтобы выбрать объекты","Toque para seleccionar objetos"),
(" · çoklu seçim"," · multi-select"," · Mehrfachauswahl"," · множественный выбор"," · selección múltiple"),
("Pencerenin ilk köşesi","First corner of the window","Erste Ecke des Fensters","Первый угол рамки","Primera esquina de la ventana"),
("Karşı köşe (sola doğru: kesişen seçim)","Opposite corner (to the left: crossing selection)","Gegenüberliegende Ecke (nach links: Kreuzen)","Противоположный угол (влево: секущая рамка)","Esquina opuesta (hacia la izquierda: captura)"),
("Başlangıç noktası","Start point","Startpunkt","Начальная точка","Punto inicial"),
("Sonraki nokta","Next point","Nächster Punkt","Следующая точка","Punto siguiente"),
("İlk nokta","First point","Erster Punkt","Первая точка","Primer punto"),
("{0} nokta · sonraki nokta","{0} points · next point","{0} Punkte · nächster Punkt","Точек: {0} · следующая точка","{0} puntos · punto siguiente"),
("Merkez noktası","Center point","Mittelpunkt","Центр","Punto central"),
("Yarıçap noktası","Radius point","Radiuspunkt","Точка радиуса","Punto de radio"),
("Yay üzerindeki ikinci nokta","Second point on the arc","Zweiter Punkt auf dem Bogen","Вторая точка на дуге","Segundo punto del arco"),
("Bitiş noktası","End point","Endpunkt","Конечная точка","Punto final"),
("İlk köşe","First corner","Erste Ecke","Первый угол","Primera esquina"),
("Karşı köşe","Opposite corner","Gegenüberliegende Ecke","Противоположный угол","Esquina opuesta"),
("Metin konumu","Text position","Textposition","Положение текста","Posición del texto"),
("İlk ölçü noktası","First dimension point","Erster Bemaßungspunkt","Первая точка размера","Primer punto de cota"),
("İkinci ölçü noktası","Second dimension point","Zweiter Bemaßungspunkt","Вторая точка размера","Segundo punto de cota"),
("Ölçü çizgisi konumu","Dimension line position","Position der Maßlinie","Положение размерной линии","Posición de la línea de cota"),
("Noktalara dokunun · hassas seçim için basılı tutun","Tap points · press and hold for precise picking","Punkte antippen · für genaue Auswahl gedrückt halten","Касайтесь точек · удерживайте для точного выбора","Toque los puntos · mantenga pulsado para precisión"),
("Sonraki nokta (basılı tut: büyüteç)","Next point (hold: magnifier)","Nächster Punkt (halten: Lupe)","Следующая точка (удерживайте: лупа)","Punto siguiente (mantener: lupa)"),
("Taban noktası","Base point","Basispunkt","Базовая точка","Punto base"),
("Hedef nokta","Destination point","Zielpunkt","Точка назначения","Punto de destino"),
("Döndürme merkezi","Rotation center","Drehpunkt","Центр поворота","Centro de rotación"),
("Açı yönü (veya değer girin)","Angle direction (or enter a value)","Winkelrichtung (oder Wert eingeben)","Направление угла (или введите значение)","Dirección del ángulo (o introduzca un valor)"),
("Ölçekleme taban noktası","Scale base point","Basispunkt für Skalierung","Базовая точка масштабирования","Punto base de escala"),
("Ayna çizgisinin ilk noktası","First point of the mirror line","Erster Punkt der Spiegelachse","Первая точка оси отражения","Primer punto de la línea de simetría"),
("Ayna çizgisinin ikinci noktası","Second point of the mirror line","Zweiter Punkt der Spiegelachse","Вторая точка оси отражения","Segundo punto de la línea de simetría"),
("Uzunluk {0} {1} · Açı {2}°","Length {0} {1} · Angle {2}°","Länge {0} {1} · Winkel {2}°","Длина {0} {1} · Угол {2}°","Longitud {0} {1} · Ángulo {2}°"),
(" · Alan {0}"," · Area {0}"," · Fläche {0}"," · Площадь {0}"," · Área {0}"),
("{0} nesne seçildi","{0} objects selected","{0} Objekte ausgewählt","Выбрано объектов: {0}","{0} objetos seleccionados"),
("Taşındı","Moved","Verschoben","Перенесено","Desplazado"),
("Kopyalandı","Copied","Kopiert","Скопировано","Copiado"),
("Ölçek çarpanı","Scale factor","Skalierfaktor","Коэффициент масштаба","Factor de escala"),
("Örn. 0,5 veya 2","E.g. 0.5 or 2","Z. B. 0,5 oder 2","Напр. 0,5 или 2","P. ej. 0,5 o 2"),
("Aynala","Mirror","Spiegeln","Зеркало","Simetría"),
("Orijinal nesneler korunsun mu?","Keep the original objects?","Originalobjekte beibehalten?","Сохранить исходные объекты?","¿Conservar los objetos originales?"),
("Hayır, sil","No, delete","Nein, löschen","Нет, удалить","No, borrar"),
("Evet, koru","Yes, keep","Ja, behalten","Да, сохранить","Sí, conservar"),
("En az iki nokta gerekir.","At least two points are needed.","Mindestens zwei Punkte erforderlich.","Нужны минимум две точки.","Se necesitan al menos dos puntos."),
("İptal","Cancel","Abbrechen","Отмена","Cancelar"),
("Tamam","OK","OK","ОК","Aceptar"),
("Metin ekle","Add text","Text hinzufügen","Добавить текст","Añadir texto"),
("Metin","Text","Text","Текст","Texto"),
("Yükseklik","Height","Höhe","Высота","Altura"),
("Ekle","Add","Hinzufügen","Добавить","Añadir"),
("Kaydetme uyarıları","Save warnings","Speicherwarnungen","Предупреждения при сохранении","Avisos al guardar"),
("Aşağıdaki öğeler DXF dosyasına yazılamıyor ve kaydedilen dosyada yer almayacak:","The following items cannot be written to DXF and will be missing from the saved file:","Die folgenden Elemente können nicht in DXF geschrieben werden und fehlen in der gespeicherten Datei:","Следующие элементы нельзя записать в DXF, их не будет в сохранённом файле:","Los siguientes elementos no se pueden escribir en DXF y no estarán en el archivo guardado:"),
("Vazgeç","Cancel","Abbrechen","Отмена","Cancelar"),
("Yine de kaydet","Save anyway","Trotzdem speichern","Всё равно сохранить","Guardar de todos modos"),
("DXF olarak kaydedildi (DWG yazma henüz desteklenmiyor)","Saved as DXF (DWG writing is not supported yet)","Als DXF gespeichert (DWG-Schreiben wird noch nicht unterstützt)","Сохранено как DXF (запись DWG пока не поддерживается)","Guardado como DXF (la escritura DWG aún no es compatible)"),
("Kaydedildi","Saved","Gespeichert","Сохранено","Guardado"),
("DXF olarak dışa aktar","Export as DXF","Als DXF exportieren","Экспорт в DXF","Exportar como DXF"),
("Dışa aktarıldı","Exported","Exportiert","Экспортировано","Exportado"),
("Dışa aktarıldı · {0} öğe yazılamadı","Exported · {0} items could not be written","Exportiert · {0} Elemente konnten nicht geschrieben werden","Экспортировано · не записано элементов: {0}","Exportado · no se pudieron escribir {0} elementos"),
("Dışa aktarılamadı: {0}","Export failed: {0}","Export fehlgeschlagen: {0}","Не удалось экспортировать: {0}","Error al exportar: {0}"),
("Kaydedilmemiş değişiklikler","Unsaved changes","Nicht gespeicherte Änderungen","Несохранённые изменения","Cambios sin guardar"),
("Çizimde kaydedilmemiş değişiklikler var.","The drawing has unsaved changes.","Die Zeichnung enthält nicht gespeicherte Änderungen.","В чертеже есть несохранённые изменения.","El dibujo tiene cambios sin guardar."),
("Kaydetme","Don't save","Nicht speichern","Не сохранять","No guardar"),
("Kaydet","Save","Speichern","Сохранить","Guardar"),
("Çizim bilgileri","Drawing info","Zeichnungsinfo","Сведения о чертеже","Información del dibujo"),
("Dosya","File","Datei","Файл","Archivo"),
("Kaynak biçim","Source format","Quellformat","Исходный формат","Formato de origen"),
("Birim","Units","Einheiten","Единицы","Unidades"),
("Kod sayfası","Code page","Codepage","Кодовая страница","Página de códigos"),
("Katman","Layer","Layer","Слой","Capa"),
("Blok","Block","Block","Блок","Bloque"),
("Nesne","Object","Objekt","Объект","Objeto"),
("Nesne türleri","Object types","Objekttypen","Типы объектов","Tipos de objeto"),
("Uyarılar","Warnings","Warnungen","Предупреждения","Avisos"),
("Özelliklerini görmek için bir nesne seçin.","Select an object to see its properties.","Wählen Sie ein Objekt, um seine Eigenschaften zu sehen.","Выберите объект, чтобы увидеть его свойства.","Seleccione un objeto para ver sus propiedades."),
("Kaydedilmedi","Not saved","Nicht gespeichert","Не сохранено","Sin guardar"),
("{0} · kayıtlı","{0} · saved","{0} · gespeichert","{0} · сохранено","{0} · guardado"),
("Geri al","Undo","Rückgängig","Отменить","Deshacer"),
("Geri al: {0}","Undo: {0}","Rückgängig: {0}","Отменить: {0}","Deshacer: {0}"),
("Yinele","Redo","Wiederherstellen","Повторить","Rehacer"),
("Yinele: {0}","Redo: {0}","Wiederherstellen: {0}","Повторить: {0}","Rehacer: {0}"),
("3B görünüm","3D view","3D-Ansicht","3D-вид","Vista 3D"),
("Tümünü seç","Select all","Alles auswählen","Выбрать всё","Seleccionar todo"),
("Açık zemin","Light background","Heller Hintergrund","Светлый фон","Fondo claro"),
("Koyu zemin","Dark background","Dunkler Hintergrund","Тёмный фон","Fondo oscuro"),
("Nesne yakalama","Object snap","Objektfang","Объектная привязка","Referencia a objetos"),
("Izgara","Grid","Raster","Сетка","Rejilla"),
("Sığdır","Fit","Einpassen","Показать всё","Ajustar"),
("Yakınlaştır","Zoom in","Vergrößern","Увеличить","Acercar"),
("Uzaklaştır","Zoom out","Verkleinern","Уменьшить","Alejar"),
("Çoklu: açık","Multi: on","Mehrfach: an","Множ.: вкл.","Múltiple: sí"),
("Çoklu","Multi","Mehrfach","Множ.","Múltiple"),
("Pencere","Window","Fenster","Рамка","Ventana"),
("Bitir","Finish","Fertig","Готово","Terminar"),
("Kapat","Close","Schließen","Закрыть","Cerrar"),
("Geri","Back","Zurück","Назад","Atrás"),
("Yarıçap gir","Enter radius","Radius eingeben","Ввести радиус","Introducir radio"),
("Yarıçap","Radius","Radius","Радиус","Radio"),
("Uzunluk/açı","Length/angle","Länge/Winkel","Длина/угол","Longitud/ángulo"),
("Uzunluk","Length","Länge","Длина","Longitud"),
("Açı","Angle","Winkel","Угол","Ángulo"),
("ΔX/ΔY gir","Enter ΔX/ΔY","ΔX/ΔY eingeben","Ввести ΔX/ΔY","Introducir ΔX/ΔY"),
("Açı gir","Enter angle","Winkel eingeben","Ввести угол","Introducir ángulo"),
("Döndürme açısı (saat yönü tersine)","Rotation angle (counterclockwise)","Drehwinkel (gegen den Uhrzeigersinn)","Угол поворота (против часовой стрелки)","Ángulo de rotación (antihorario)"),
("Temizle","Clear","Löschen","Очистить","Borrar"),
("Taşı","Move","Verschieben","Перенести","Desplazar"),
("Kopyala","Copy","Kopieren","Копировать","Copiar"),
("Döndür","Rotate","Drehen","Повернуть","Girar"),
("Ölçekle","Scale","Skalieren","Масштаб","Escalar"),
("Özellikler","Properties","Eigenschaften","Свойства","Propiedades"),
("Sil","Delete","Löschen","Удалить","Borrar"),
("Bırak","Deselect","Abwählen","Снять выбор","Deseleccionar"),
("{0} · Katman: {1}","{0} · Layer: {1}","{0} · Layer: {1}","{0} · Слой: {1}","{0} · Capa: {1}"),
("Katman: {0} · Çizgi: Devamlı","Layer: {0} · Linetype: Continuous","Layer: {0} · Linientyp: Durchgehend","Слой: {0} · Тип линий: Сплошная","Capa: {0} · Tipo de línea: Continua"),
("Katmanlar","Layers","Layer","Слои","Capas"),
("{0} katman","{0} layers","{0} Layer","Слоёв: {0}","{0} capas"),
# --- araç adları
("Seç","Select","Auswählen","Выбрать","Seleccionar"),
("Çizgi","Line","Linie","Отрезок","Línea"),
("Poliçizgi","Polyline","Polylinie","Полилиния","Polilínea"),
("Daire","Circle","Kreis","Окружность","Círculo"),
("Yay","Arc","Bogen","Дуга","Arco"),
("Dikdörtgen","Rectangle","Rechteck","Прямоугольник","Rectángulo"),
("Ölçü","Dimension","Bemaßung","Размер","Cota"),
("Ölç","Measure","Messen","Измерить","Medir"),
# --- katmanlar
("İşlem başarısız","Operation failed","Vorgang fehlgeschlagen","Операция не выполнена","La operación falló"),
("Yeni katman","New layer","Neuer Layer","Новый слой","Nueva capa"),
("Katman adı","Layer name","Layername","Имя слоя","Nombre de capa"),
("{0} · renk","{0} · color","{0} · Farbe","{0} · цвет","{0} · color"),
("Tümü","All","Alle","Все","Todas"),
("Katman ara","Search layers","Layer suchen","Поиск слоёв","Buscar capas"),
("Geçerli","Current","Aktuell","Текущий","Actual"),
("{0} nesne","{0} objects","{0} Objekte","Объектов: {0}","{0} objetos"),
(" · dondurulmuş"," · frozen"," · gefroren"," · заморожен"," · inutilizada"),
(" · kilitli"," · locked"," · gesperrt"," · заблокирован"," · bloqueada"),
("Gizle","Hide","Ausblenden","Скрыть","Ocultar"),
("Göster","Show","Einblenden","Показать","Mostrar"),
("Kilidi aç","Unlock","Entsperren","Разблокировать","Desbloquear"),
("Kilitle","Lock","Sperren","Заблокировать","Bloquear"),
# --- özellikler
("Değiştirilemedi","Could not change","Konnte nicht geändert werden","Не удалось изменить","No se pudo cambiar"),
("Evet","Yes","Ja","Да","Sí"),
("Hayır","No","Nein","Нет","No"),
("Uygula","Apply","Anwenden","Применить","Aplicar"),
("Geçerli bir sayı girin.","Enter a valid number.","Geben Sie eine gültige Zahl ein.","Введите допустимое число.","Introduzca un número válido."),
("Katman seç","Choose layer","Layer wählen","Выбрать слой","Elegir capa"),
("Katmanı değiştir","Change layer","Layer ändern","Изменить слой","Cambiar capa"),
("Renk","Color","Farbe","Цвет","Color"),
("Çizgi tipi","Linetype","Linientyp","Тип линий","Tipo de línea"),
("Katmana göre","ByLayer","VonLayer","ПоСлою","PorCapa"),
# --- 3B
("3B · {0}","3D · {0}","3D · {0}","3D · {0}","3D · {0}"),
("Paralel görünüm","Parallel view","Parallelansicht","Параллельная проекция","Vista paralela"),
("Perspektif","Perspective","Perspektive","Перспектива","Perspectiva"),
("Bu çizimde yükseklik (Z), kalınlık veya 3B yüz bilgisi yok; çizim düz olarak gösteriliyor.","This drawing has no elevation (Z), thickness or 3D face data; it is shown flat.","Diese Zeichnung enthält keine Erhebung (Z), Objekthöhe oder 3D-Flächen; sie wird flach angezeigt.","В чертеже нет данных об уровне (Z), высоте или 3D-гранях; он показан плоским.","Este dibujo no tiene elevación (Z), altura de objeto ni caras 3D; se muestra plano."),
("İzometrik","Isometric","Isometrisch","Изометрия","Isométrica"),
("Üst","Top","Oben","Сверху","Superior"),
("Ön","Front","Vorne","Спереди","Frontal"),
("Sağ","Right","Rechts","Справа","Derecha"),
("Arka","Back","Hinten","Сзади","Posterior"),
("Z ölçeği","Z scale","Z-Skalierung","Масштаб Z","Escala Z"),
("{0} kenar","{0} edges","{0} Kanten","Рёбер: {0}","{0} aristas"),
# --- yasal / destek
("Gizlilik politikası","Privacy policy","Datenschutzerklärung","Политика конфиденциальности","Política de privacidad"),
("Destek","Support","Support","Поддержка","Soporte"),
("Yardım ve geri bildirim","Help and feedback","Hilfe und Feedback","Помощь и отзывы","Ayuda y comentarios"),
("Bir dosya açılmıyorsa veya hatalı görünüyorsa, lütfen dosyanın hangi programla ve hangi sürümde kaydedildiğini belirterek bize yazın. Desteklenmeyen özellikler uygulamada açıkça \"desteklenmiyor\" olarak bildirilir.",
 "If a file does not open or looks wrong, please write to us and tell us which program and version it was saved with. Unsupported features are clearly reported as \"not supported\" in the app.",
 "Wenn sich eine Datei nicht öffnen lässt oder falsch aussieht, schreiben Sie uns bitte, mit welchem Programm und welcher Version sie gespeichert wurde. Nicht unterstützte Funktionen werden in der App deutlich als „nicht unterstützt“ gekennzeichnet.",
 "Если файл не открывается или отображается неверно, напишите нам, указав, в какой программе и версии он был сохранён. Неподдерживаемые функции в приложении явно помечаются как «не поддерживается».",
 "Si un archivo no se abre o se ve mal, escríbanos indicando con qué programa y versión se guardó. Las funciones no compatibles se indican claramente como \"no compatible\" en la aplicación."),
("E-posta","Email","E-Mail","Эл. почта","Correo electrónico"),
("Henüz tanımlanmadı","Not set yet","Noch nicht festgelegt","Пока не указано","Aún no definido"),
("Adres kopyalandı","Address copied","Adresse kopiert","Адрес скопирован","Dirección copiada"),
("Desteklenen biçimler","Supported formats","Unterstützte Formate","Поддерживаемые форматы","Formatos compatibles"),
("• DXF (ASCII, R12–2018): açma ve kaydetme","• DXF (ASCII, R12–2018): open and save","• DXF (ASCII, R12–2018): öffnen und speichern","• DXF (ASCII, R12–2018): открытие и сохранение","• DXF (ASCII, R12–2018): abrir y guardar"),
("• DXF ikili (binary): desteklenmiyor","• Binary DXF: not supported","• Binäres DXF: nicht unterstützt","• Двоичный DXF: не поддерживается","• DXF binario: no compatible"),
("• DWG açma: AutoCAD 2000, 2004, 2010, 2013 ve 2018 biçimleri","• DWG open: AutoCAD 2000, 2004, 2010, 2013 and 2018 formats","• DWG öffnen: Formate AutoCAD 2000, 2004, 2010, 2013 und 2018","• Открытие DWG: форматы AutoCAD 2000, 2004, 2010, 2013 и 2018","• Abrir DWG: formatos AutoCAD 2000, 2004, 2010, 2013 y 2018"),
("• DWG 2007–2009 (AC1021) ve R14 ve öncesi: henüz açılamıyor","• DWG 2007–2009 (AC1021) and R14 or older: cannot be opened yet","• DWG 2007–2009 (AC1021) und R14 oder älter: noch nicht lesbar","• DWG 2007–2009 (AC1021) и R14 и старше: пока не открываются","• DWG 2007–2009 (AC1021) y R14 o anteriores: aún no se pueden abrir"),
("• DWG kaydetme: henüz yok; DWG çizimler DXF olarak kaydedilir","• DWG save: not yet; DWG drawings are saved as DXF","• DWG speichern: noch nicht; DWG-Zeichnungen werden als DXF gespeichert","• Сохранение DWG: пока нет; чертежи DWG сохраняются как DXF","• Guardar DWG: aún no; los dibujos DWG se guardan como DXF"),
("• Çizilemeyen nesneler (3B katı, bölge, çok satırlı kılavuz vb.) açılışta listelenir","• Objects that cannot be displayed (3D solids, regions, multileaders, etc.) are listed on opening","• Nicht darstellbare Objekte (3D-Volumenkörper, Regionen, Multi-Führungslinien usw.) werden beim Öffnen aufgelistet","• Неотображаемые объекты (3D-тела, области, мультивыноски и т. п.) перечисляются при открытии","• Los objetos que no se pueden mostrar (sólidos 3D, regiones, directrices múltiples, etc.) se enumeran al abrir"),
# --- Pro
("CADGo Pro etkin. Teşekkürler!","CADGo Pro is active. Thank you!","CADGo Pro ist aktiv. Vielen Dank!","CADGo Pro активен. Спасибо!","CADGo Pro está activo. ¡Gracias!"),
("\"{0}\" Pro üyelikle kullanılabilir.","\"{0}\" is available with Pro.","„{0}“ ist mit Pro verfügbar.","«{0}» доступно в Pro.","\"{0}\" está disponible con Pro."),
("Satın alımları geri yükle","Restore purchases","Käufe wiederherstellen","Восстановить покупки","Restaurar compras"),
("Abonelik, mağaza hesabınız üzerinden yönetilir ve iptal edilmedikçe dönem sonunda otomatik yenilenir. İptal, mağaza abonelik ayarlarından yapılır. Ücretsiz sürümde görüntüleme, temel çizim ve düzenleme, ölçüm, ölçülendirme ve cihaza kaydetme her zaman kullanılabilir.",
 "The subscription is managed through your store account and renews automatically at the end of each period unless cancelled. Cancel in the store's subscription settings. Viewing, basic drawing and editing, measuring, dimensioning and saving to the device are always available in the free version.",
 "Das Abo wird über Ihr Store-Konto verwaltet und verlängert sich am Ende jedes Zeitraums automatisch, sofern es nicht gekündigt wird. Kündigen Sie in den Abo-Einstellungen des Stores. Anzeigen, einfaches Zeichnen und Bearbeiten, Messen, Bemaßen und Speichern auf dem Gerät sind in der kostenlosen Version immer verfügbar.",
 "Подписка управляется через учётную запись магазина и продлевается автоматически в конце каждого периода, если её не отменить. Отменить можно в настройках подписок магазина. Просмотр, базовое черчение и редактирование, измерение, образмеривание и сохранение на устройство всегда доступны в бесплатной версии.",
 "La suscripción se gestiona desde su cuenta de la tienda y se renueva automáticamente al final de cada periodo salvo que la cancele. Cancele en los ajustes de suscripciones de la tienda. La visualización, el dibujo y la edición básicos, la medición, la acotación y el guardado en el dispositivo siempre están disponibles en la versión gratuita."),
("Aylık","Monthly","Monatlich","Ежемесячно","Mensual"),
("Yıllık","Yearly","Jährlich","Ежегодно","Anual"),
("/yıl","/year","/Jahr","/год","/año"),
("%17 tasarruf","Save 17%","17 % sparen","Экономия 17%","Ahorra un 17 %"),
# --- dosya işlemleri
("Dosya seçilemedi: {0}","Could not pick the file: {0}","Datei konnte nicht ausgewählt werden: {0}","Не удалось выбрать файл: {0}","No se pudo elegir el archivo: {0}"),
("Yalnızca DWG ve DXF dosyaları açılabilir.","Only DWG and DXF files can be opened.","Nur DWG- und DXF-Dateien können geöffnet werden.","Можно открывать только файлы DWG и DXF.","Solo se pueden abrir archivos DWG y DXF."),
("Dosya okunamadı: {0}","Could not read the file: {0}","Datei konnte nicht gelesen werden: {0}","Не удалось прочитать файл: {0}","No se pudo leer el archivo: {0}"),
("{0} açılıyor…","Opening {0}…","{0} wird geöffnet…","Открытие {0}…","Abriendo {0}…"),
("Yeni çizim","New drawing","Neue Zeichnung","Новый чертёж","Nuevo dibujo"),
("Çizim adı","Drawing name","Zeichnungsname","Имя чертежа","Nombre del dibujo"),
("Birim: {0} ({1})","Units: {0} ({1})","Einheiten: {0} ({1})","Единицы: {0} ({1})","Unidades: {0} ({1})"),
("Oluştur","Create","Erstellen","Создать","Crear"),
("Dosya açılamadı: {0}","Could not open the file: {0}","Datei konnte nicht geöffnet werden: {0}","Не удалось открыть файл: {0}","No se pudo abrir el archivo: {0}"),
("Örnek plan","Sample plan","Beispielplan","Пример плана","Plano de ejemplo"),
("Sırala","Sort","Sortieren","Сортировка","Ordenar"),
("Dosya içe aktar","Import file","Datei importieren","Импорт файла","Importar archivo"),
("Dosya ara","Search files","Dateien suchen","Поиск файлов","Buscar archivos"),
("Favoriler","Favorites","Favoriten","Избранное","Favoritos"),
("Henüz dosya yok","No files yet","Noch keine Dateien","Файлов пока нет","Aún no hay archivos"),
("Sonuç bulunamadı","No results","Keine Ergebnisse","Ничего не найдено","Sin resultados"),
("Bildirimler","Notifications","Benachrichtigungen","Уведомления","Notificaciones"),
("Yeni bildirim yok","No new notifications","Keine neuen Benachrichtigungen","Новых уведомлений нет","No hay notificaciones nuevas"),
# --- ana sayfa
("Profesyonel CAD\nçizimleri ","Professional CAD\ndrawings ","Professionelle CAD-\nZeichnungen ","Профессиональные\nCAD-чертежи ","Planos CAD\nprofesionales "),
("mobilde.","on mobile.","mobil.","на телефоне.","en el móvil."),
("DWG ve DXF çizimlerinizi açın, düzenleyin ve cihazınızda saklayın.","Open and edit your DWG and DXF drawings and keep them on your device.","Öffnen und bearbeiten Sie Ihre DWG- und DXF-Zeichnungen und speichern Sie sie auf Ihrem Gerät.","Открывайте и редактируйте чертежи DWG и DXF и храните их на устройстве.","Abra y edite sus dibujos DWG y DXF y guárdelos en su dispositivo."),
("DWG Aç","Open DWG","DWG öffnen","Открыть DWG","Abrir DWG"),
("Son çizimler","Recent drawings","Letzte Zeichnungen","Недавние чертежи","Dibujos recientes"),
("Tümünü gör","See all","Alle anzeigen","Показать все","Ver todo"),
("Henüz çizim yok","No drawings yet","Noch keine Zeichnungen","Чертежей пока нет","Aún no hay dibujos"),
("Bir dosya açın, yeni çizim başlatın veya örnek planı inceleyin.","Open a file, start a new drawing or explore the sample plan.","Öffnen Sie eine Datei, beginnen Sie eine neue Zeichnung oder sehen Sie sich den Beispielplan an.","Откройте файл, начните новый чертёж или посмотрите пример плана.","Abra un archivo, empiece un dibujo nuevo o explore el plano de ejemplo."),
("Örnek planı aç","Open sample plan","Beispielplan öffnen","Открыть пример плана","Abrir plano de ejemplo"),
# --- ayarlar
("Dil","Language","Sprache","Язык","Idioma"),
("Cihaz dili","Device language","Gerätesprache","Язык устройства","Idioma del dispositivo"),
("Ölçü birimi","Drawing units","Einheiten","Единицы","Unidades"),
("Pro özellikleri","Pro features","Pro-Funktionen","Функции Pro","Funciones Pro"),
("Yeni çizimlerde kullanılır. Açılan dosyalar kendi birimini korur.","Used for new drawings. Opened files keep their own units.","Wird für neue Zeichnungen verwendet. Geöffnete Dateien behalten ihre eigenen Einheiten.","Используется для новых чертежей. Открытые файлы сохраняют свои единицы.","Se usa en los dibujos nuevos. Los archivos abiertos conservan sus unidades."),
("Varsayılan kayıt biçimi","Default save format","Standard-Speicherformat","Формат сохранения по умолчанию","Formato de guardado predeterminado"),
("DXF (AutoCAD 2000)","DXF (AutoCAD 2000)","DXF (AutoCAD 2000)","DXF (AutoCAD 2000)","DXF (AutoCAD 2000)"),
("DWG yazma henüz desteklenmiyor","DWG writing is not supported yet","DWG-Schreiben wird noch nicht unterstützt","Запись DWG пока не поддерживается","La escritura DWG aún no es compatible"),
("Yerel kullanıcı","Local user","Lokaler Benutzer","Локальный пользователь","Usuario local"),
("CADGo Pro üyesi","CADGo Pro member","CADGo Pro-Mitglied","Участник CADGo Pro","Miembro de CADGo Pro"),
("Ücretsiz sürüm · hesap gerekmez","Free version · no account needed","Kostenlose Version · kein Konto nötig","Бесплатная версия · без учётной записи","Versión gratuita · sin cuenta"),
("Pro üyeliğiniz etkin. Aboneliği mağaza hesabınızdan yönetebilirsiniz.","Your Pro membership is active. Manage the subscription in your store account.","Ihre Pro-Mitgliedschaft ist aktiv. Verwalten Sie das Abo in Ihrem Store-Konto.","Подписка Pro активна. Управлять ею можно в учётной записи магазина.","Su suscripción Pro está activa. Gestiónela desde su cuenta de la tienda."),
("3B görünüm, gelişmiş düzenleme ve dışa aktarma.","3D view, advanced editing and export.","3D-Ansicht, erweiterte Bearbeitung und Export.","3D-вид, расширенное редактирование и экспорт.","Vista 3D, edición avanzada y exportación."),
("Genel Ayarlar","General","Allgemein","Общие","General"),
("Karanlık tema","Dark theme","Dunkles Design","Тёмная тема","Tema oscuro"),
("Çizim zemini koyu","Dark drawing background","Dunkler Zeichenhintergrund","Тёмный фон чертежа","Fondo de dibujo oscuro"),
("Izgara (Grid)","Grid","Raster","Сетка","Rejilla"),
("Nişangâh (Snap)","Object snap","Objektfang","Объектная привязка","Referencia a objetos"),
("Uç, orta, merkez noktalarını yakala","Snap to end, mid and center points","End-, Mittel- und Zentrumspunkte fangen","Привязка к концам, серединам и центрам","Referencia a puntos finales, medios y centros"),
("Depolama","Storage","Speicher","Хранилище","Almacenamiento"),
("Yerel depolama","Local storage","Lokaler Speicher","Локальное хранилище","Almacenamiento local"),
("{0} · {1} çizim","{0} · {1} drawings","{0} · {1} Zeichnungen","{0} · чертежей: {1}","{0} · {1} dibujos"),
("Çizimler yalnızca bu cihazda saklanır; buluta gönderilmez.","Drawings are stored only on this device; nothing is sent to the cloud.","Zeichnungen werden nur auf diesem Gerät gespeichert, nicht in der Cloud.","Чертежи хранятся только на этом устройстве и не отправляются в облако.","Los dibujos se guardan solo en este dispositivo; no se envían a la nube."),
("Dosya Tercihleri","File preferences","Dateieinstellungen","Параметры файлов","Preferencias de archivo"),
("Varsayılan dosya formatı","Default file format","Standard-Dateiformat","Формат файла по умолчанию","Formato de archivo predeterminado"),
("Hakkında","About","Über","О приложении","Acerca de"),
("Açık kaynak lisansları","Open source licenses","Open-Source-Lizenzen","Лицензии открытого ПО","Licencias de código abierto"),
("Geri yükleme istendi","Restore requested","Wiederherstellung angefordert","Запрошено восстановление","Restauración solicitada"),
("Geliştirici: Pro test modu","Developer: Pro test mode","Entwickler: Pro-Testmodus","Разработчик: тестовый режим Pro","Desarrollador: modo de prueba Pro"),
("Yalnızca geliştirme sürümünde","Development builds only","Nur in Entwicklungsversionen","Только в сборке для разработки","Solo en versiones de desarrollo"),
("CADGo · çekirdek {0}","CADGo · engine {0}","CADGo · Kern {0}","CADGo · ядро {0}","CADGo · motor {0}"),
("{0} ile devam et","Continue with {0}","Weiter mit {0}","Продолжить с {0}","Continuar con {0}"),
("Yeni çizimde kullan","Use in a new drawing","In neuer Zeichnung verwenden","Использовать в новом чертеже","Usar en un dibujo nuevo"),
("Dosya açıp kullan","Open a file to use","Datei öffnen und verwenden","Открыть файл и использовать","Abrir un archivo para usar"),
# --- araçlar sekmesi
("Çizim ve düzenleme araçları","Drawing and editing tools","Zeichen- und Bearbeitungswerkzeuge","Инструменты черчения и редактирования","Herramientas de dibujo y edición"),
("Nesneleri seçin, taşıyın, kopyalayın ve silin","Select, move, copy and delete objects","Objekte auswählen, verschieben, kopieren und löschen","Выбирайте, перемещайте, копируйте и удаляйте объекты","Seleccione, desplace, copie y borre objetos"),
("İki nokta arasında düz çizgi çizin","Draw a straight line between two points","Gerade Linie zwischen zwei Punkten zeichnen","Отрезок между двумя точками","Dibuje una línea recta entre dos puntos"),
("Birleşik çizgi parçaları oluşturun","Create connected line segments","Verbundene Liniensegmente erstellen","Создавайте связанные сегменты","Cree segmentos de línea conectados"),
("Merkez ve yarıçap ile daire çizin","Draw a circle by center and radius","Kreis mit Mittelpunkt und Radius zeichnen","Окружность по центру и радиусу","Dibuje un círculo por centro y radio"),
("Üç noktadan geçen yay çizin","Draw an arc through three points","Bogen durch drei Punkte zeichnen","Дуга по трём точкам","Dibuje un arco por tres puntos"),
("İki köşe ile dikdörtgen çizin","Draw a rectangle by two corners","Rechteck über zwei Ecken zeichnen","Прямоугольник по двум углам","Dibuje un rectángulo por dos esquinas"),
("Çizime metin ve not ekleyin","Add text and notes to the drawing","Text und Notizen zur Zeichnung hinzufügen","Добавляйте текст и заметки","Añada texto y notas al dibujo"),
("Ölçülendirme","Dimensioning","Bemaßung","Размеры","Acotación"),
("Hizalı ölçü çizgisi ekleyin","Add an aligned dimension","Ausgerichtete Bemaßung hinzufügen","Параллельный размер","Añada una cota alineada"),
("Mesafe, açı ve alan ölçün","Measure distance, angle and area","Abstand, Winkel und Fläche messen","Измеряйте расстояние, угол и площадь","Mida distancias, ángulos y áreas"),
("Katmanları gösterin, gizleyin ve kilitleyin","Show, hide and lock layers","Layer ein-/ausblenden und sperren","Показывайте, скрывайте и блокируйте слои","Muestre, oculte y bloquee capas"),
# --- tarih / proje kartı
("Bugün {0}","Today {0}","Heute {0}","Сегодня {0}","Hoy {0}"),
("Dün {0}","Yesterday {0}","Gestern {0}","Вчера {0}","Ayer {0}"),
("{0} · {1} nesne · {2} katman","{0} · {1} objects · {2} layers","{0} · {1} Objekte · {2} Layer","{0} · объектов: {1} · слоёв: {2}","{0} · {1} objetos · {2} capas"),
("Aç","Open","Öffnen","Открыть","Abrir"),
("Favorilerden çıkar","Remove from favorites","Aus Favoriten entfernen","Убрать из избранного","Quitar de favoritos"),
("Favorilere ekle","Add to favorites","Zu Favoriten hinzufügen","В избранное","Añadir a favoritos"),
("Yeniden adlandır","Rename","Umbenennen","Переименовать","Cambiar nombre"),
("Çoğalt","Duplicate","Duplizieren","Дублировать","Duplicar"),
("Silinsin mi?","Delete?","Löschen?","Удалить?","¿Borrar?"),
("\"{0}\" cihazdan kalıcı olarak silinecek.","\"{0}\" will be permanently deleted from the device.","„{0}“ wird dauerhaft vom Gerät gelöscht.","«{0}» будет безвозвратно удалён с устройства.","\"{0}\" se borrará definitivamente del dispositivo."),
]

PRIVACY = {
'en': """CADGo privacy policy

Data collected
CADGo does not collect any personal data, does not ask you to create an account and contains no ads. The app has no analytics or tracking tools.

Your drawings
Drawings you open and create are stored only on your device, in the app's own folder. The file list and project details (name, size, date, favorite) are kept in a local SQLite database on the device. This data is never sent to any server. When you delete the app, this data is deleted too.

File access
The app only accesses the files you choose. When exporting, the file is written to the location you choose.

Subscriptions
Pro subscription purchases are handled by Google Play or the App Store. Your payment details are not shared with CADGo; the app only receives from the store whether your subscription is active.

Internet connection
The app communicates only with the device's store service for subscription status. Your drawings are never sent over the internet.

Children
The app does not knowingly collect data from children.

Changes
If this policy changes, the current version will be published in the app and on the store page.
""",
'de': """CADGo Datenschutzerklärung

Erhobene Daten
CADGo erhebt keine personenbezogenen Daten, verlangt kein Konto und enthält keine Werbung. Die App enthält keine Analyse- oder Tracking-Tools.

Ihre Zeichnungen
Zeichnungen, die Sie öffnen und erstellen, werden nur auf Ihrem Gerät im eigenen Ordner der App gespeichert. Die Dateiliste und Projektangaben (Name, Größe, Datum, Favorit) werden in einer lokalen SQLite-Datenbank auf dem Gerät gespeichert. Diese Daten werden an keinen Server gesendet. Wenn Sie die App löschen, werden auch diese Daten gelöscht.

Dateizugriff
Die App greift nur auf die von Ihnen gewählten Dateien zu. Beim Export wird die Datei an den von Ihnen gewählten Ort geschrieben.

Abonnements
Käufe des Pro-Abos werden über Google Play oder den App Store abgewickelt. Ihre Zahlungsdaten werden nicht mit CADGo geteilt; die App erfährt vom Store nur, ob Ihr Abo aktiv ist.

Internetverbindung
Die App kommuniziert nur für den Abo-Status mit dem Store-Dienst des Geräts. Ihre Zeichnungen werden nicht über das Internet gesendet.

Kinder
Die App erhebt wissentlich keine Daten von Kindern.

Änderungen
Wenn sich diese Erklärung ändert, wird die aktuelle Fassung in der App und auf der Store-Seite veröffentlicht.
""",
'ru': """Политика конфиденциальности CADGo

Собираемые данные
CADGo не собирает персональные данные, не требует создавать учётную запись и не содержит рекламы. В приложении нет средств аналитики или отслеживания.

Ваши чертежи
Открытые и созданные чертежи хранятся только на вашем устройстве, в собственной папке приложения. Список файлов и сведения о проектах (имя, размер, дата, избранное) хранятся в локальной базе данных SQLite на устройстве. Эти данные никогда не отправляются на сервер. При удалении приложения эти данные также удаляются.

Доступ к файлам
Приложение получает доступ только к выбранным вами файлам. При экспорте файл записывается в выбранное вами место.

Подписки
Покупки подписки Pro обрабатываются Google Play или App Store. Ваши платёжные данные не передаются CADGo; приложение получает от магазина только сведения о том, активна ли подписка.

Подключение к интернету
Приложение обращается только к службе магазина на устройстве для проверки подписки. Ваши чертежи не отправляются через интернет.

Дети
Приложение сознательно не собирает данные детей.

Изменения
При изменении политики актуальная версия будет опубликована в приложении и на странице магазина.
""",
'es': """Política de privacidad de CADGo

Datos recopilados
CADGo no recopila datos personales, no le pide crear una cuenta y no contiene anuncios. La aplicación no incluye herramientas de análisis ni de seguimiento.

Sus dibujos
Los dibujos que abre y crea se guardan solo en su dispositivo, en la carpeta propia de la aplicación. La lista de archivos y los datos del proyecto (nombre, tamaño, fecha, favorito) se guardan en una base de datos SQLite local en el dispositivo. Estos datos nunca se envían a ningún servidor. Al eliminar la aplicación, también se eliminan estos datos.

Acceso a archivos
La aplicación solo accede a los archivos que usted elige. Al exportar, el archivo se escribe en la ubicación que usted elige.

Suscripciones
Las compras de la suscripción Pro las gestiona Google Play o App Store. Sus datos de pago no se comparten con CADGo; la aplicación solo recibe de la tienda si su suscripción está activa.

Conexión a internet
La aplicación solo se comunica con el servicio de la tienda del dispositivo para conocer el estado de la suscripción. Sus dibujos no se envían por internet.

Niños
La aplicación no recopila deliberadamente datos de niños.

Cambios
Si esta política cambia, la versión actual se publicará en la aplicación y en la página de la tienda.
""",
}

if __name__ == '__main__':
    import pathlib, re, subprocess, sys
    root = pathlib.Path(__file__).resolve().parent.parent
    sys.path.insert(0, str(root / 'tool'))
    from extract_l10n import keys
    rows = {}
    for r in A:
        assert len(r) == 5, r
        if r[0] in rows:
            assert rows[r[0]] == r[1:], ('aynı anahtar farklı çeviri', r[0])
        rows[r[0]] = r[1:]
    src_keys = keys()
    priv = next(k for k in src_keys if k.startswith('CADGo gizlilik politikası'))
    rows[priv] = (PRIVACY['en'], PRIVACY['de'], PRIVACY['ru'], PRIVACY['es'])
    missing = [k for k in src_keys if k not in rows]
    unused = [k for k in rows if k not in src_keys]
    if missing:
        sys.exit('Çevirisi olmayan metinler:\n' + '\n'.join(missing))
    for k, v in rows.items():
        for t in v:
            for i in range(10):
                ph = '{%d}' % i
                if (ph in k) != (ph in t):
                    sys.exit(f'Yer tutucu uyuşmuyor: {k!r} -> {t!r}')
    esc = lambda s: s.replace('\\', '\\\\').replace('\n', '\\n').replace('\t', ' ')
    lines = ['# Uygulama metinleri — tool/app_strings.py tarafından üretilir.', '# tr\ten\tde\tru\tes']
    for k in src_keys:
        lines.append('\t'.join(esc(x) for x in (k, *rows[k])))
    (root / 'l10n/app.tsv').write_text('\n'.join(lines) + '\n', encoding='utf-8')
    print(len(src_keys), 'metin;', 'kullanılmayan:', unused)
