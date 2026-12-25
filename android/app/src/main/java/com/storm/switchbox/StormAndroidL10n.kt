package com.storm.switchbox

import java.util.Locale

/**
 * 16-language localization table for native Android dialogs, toasts,
 * built-in No-SAF file/folder browser, and foreground service notifications.
 */
object StormAndroidL10n {
    private const val K_BG_CHANNEL = 0
    private const val K_BG_RUNNING = 1
    private const val K_BG_READY = 2
    private const val K_BG_ACTIVE = 3
    private const val K_PAUSE = 4
    private const val K_RESUME = 5
    private const val K_STOP = 6
    private const val K_CF_TITLE = 7
    private const val K_CF_SAVED = 8
    private const val K_CLOSE = 9
    private const val K_COPIED = 10
    private const val K_PICK_FILES = 11
    private const val K_PICK_FOLDER = 12
    private const val K_SELECT_HERE = 13
    private const val K_CONFIRM = 14
    private const val K_CANCEL = 15
    private const val K_STORAGE = 16
    private const val K_NO_SAF_FALLBACK = 17
    private const val K_IMPORTING = 18
    private const val K_EMPTY_DIR = 19

    private val table: Map<String, Array<String>> = mapOf(
        "de" to arrayOf(
            "Hintergrundaufgaben", "Laeuft im Hintergrund", "Bereit im Hintergrund", "Aktiv",
            "Pause", "Fortsetzen", "Stopp", "Cloudflare-Pruefung", "Cloudflare-Cookies gespeichert",
            "Schliessen", "Kopiert", "Dateien auswaehlen", "Ordner auswaehlen", "Diesen Ordner waehlen",
            "Auswaehlen", "Abbrechen", "Speicher", "System-Dateiauswahl fehlt - interner Browser",
            "Dateien werden vorbereitet...", "Ordner ist leer"
        ),
        "en" to arrayOf(
            "Background tasks", "Running in background", "Ready in background", "Active",
            "Pause", "Resume", "Stop", "Cloudflare verification", "Cloudflare cookies saved",
            "Close", "Copied", "Select files", "Select folder", "Select this folder",
            "Select", "Cancel", "Storage", "System picker unavailable - built-in browser",
            "Preparing selected files...", "Folder is empty"
        ),
        "es" to arrayOf(
            "Tareas en segundo plano", "Ejecutando en segundo plano", "Listo en segundo plano", "Activo",
            "Pausa", "Reanudar", "Detener", "Verificacion de Cloudflare", "Cookies de Cloudflare guardadas",
            "Cerrar", "Copiado", "Seleccionar archivos", "Seleccionar carpeta", "Usar esta carpeta",
            "Seleccionar", "Cancelar", "Almacenamiento", "Sin selector SAF - explorador integrado",
            "Preparando archivos...", "La carpeta esta vacia"
        ),
        "fr" to arrayOf(
            "Taches en arriere-plan", "Execution en arriere-plan", "Pret en arriere-plan", "Actif",
            "Pause", "Reprendre", "Arreter", "Verification Cloudflare", "Cookies Cloudflare enregistres",
            "Fermer", "Copie", "Choisir des fichiers", "Choisir un dossier", "Utiliser ce dossier",
            "Choisir", "Annuler", "Stockage", "Selecteur SAF absent - navigateur integre",
            "Preparation des fichiers...", "Dossier vide"
        ),
        "it" to arrayOf(
            "Attivita in background", "In esecuzione in background", "Pronto in background", "Attivo",
            "Pausa", "Riprendi", "Ferma", "Verifica Cloudflare", "Cookie Cloudflare salvati",
            "Chiudi", "Copiato", "Seleziona file", "Seleziona cartella", "Usa questa cartella",
            "Seleziona", "Annulla", "Memoria", "Selettore SAF assente - browser integrato",
            "Preparazione dei file...", "Cartella vuota"
        ),
        "pt-BR" to arrayOf(
            "Tarefas em segundo plano", "Executando em segundo plano", "Pronto em segundo plano", "Ativo",
            "Pausar", "Retomar", "Parar", "Verificacao Cloudflare", "Cookies Cloudflare salvos",
            "Fechar", "Copiado", "Selecionar arquivos", "Selecionar pasta", "Usar esta pasta",
            "Selecionar", "Cancelar", "Armazenamento", "Seletor SAF ausente - navegador interno",
            "Preparando arquivos...", "Pasta vazia"
        ),
        "vi" to arrayOf(
            "Tac vu nen", "Dang chay nen", "San sang chay nen", "Dang hoat dong",
            "Tam dung", "Tiep tuc", "Dung", "Xac minh Cloudflare", "Da luu cookie Cloudflare",
            "Dong", "Da sao chep", "Chon tep", "Chon thu muc", "Chon thu muc nay",
            "Chon", "Huy", "Bo nho", "Thieu SAF he thong - mo trinh duyet noi bo",
            "Dang chuan bi tep...", "Thu muc trong"
        ),
        "be" to arrayOf(
            "Фонавыя задачы", "Працуе ў фоне", "Гатова ў фоне", "Актыўна",
            "Паўза", "Працягнуць", "Стоп", "Праверка Cloudflare", "Cookie Cloudflare захаваны",
            "Закрыць", "Скапіравана", "Выбраць файлы", "Выбраць папку", "Выбраць гэтую папку",
            "Выбраць", "Адмена", "Сховішча", "Сістэмны SAF адсутнічае - убудаваны праваднік",
            "Падрыхтоўка файлаў...", "Папка пустая"
        ),
        "ru" to arrayOf(
            "Фоновые задачи", "Работает в фоне", "Готово в фоне", "Активно",
            "Пауза", "Продолжить", "Стоп", "Проверка Cloudflare", "Cookie Cloudflare сохранены",
            "Закрыть", "Скопировано", "Выбор файлов", "Выбор папки", "Выбрать эту папку",
            "Выбрать", "Отмена", "Накопитель", "Системный SAF недоступен - встроенный проводник",
            "Подготовка файлов...", "Папка пуста"
        ),
        "uk" to arrayOf(
            "Фонові завдання", "Працює у фоні", "Готово у фоні", "Активно",
            "Пауза", "Продовжити", "Стоп", "Перевірка Cloudflare", "Cookie Cloudflare збережено",
            "Закрити", "Скопійовано", "Вибрати файли", "Вибрати теку", "Вибрати цю теку",
            "Вибрати", "Скасувати", "Сховище", "Системний SAF недоступний - вбудований провідник",
            "Підготовка файлів...", "Тека порожня"
        ),
        "ur" to arrayOf(
            "پس منظر کام", "پس منظر میں چل رہا ہے", "پس منظر میں تیار", "فعال",
            "وقفہ", "جاری رکھیں", "روکیں", "Cloudflare تصدیق", "Cloudflare کوکیز محفوظ ہو گئیں",
            "بند کریں", "کاپی ہو گیا", "فائلیں منتخب کریں", "فولڈر منتخب کریں", "یہ فولڈر منتخب کریں",
            "منتخب کریں", "منسوخ", "اسٹوریج", "سسٹم SAF دستیاب نہیں - بلٹ ان براؤزر",
            "فائلیں تیار کی جا رہی ہیں...", "فولڈر خالی ہے"
        ),
        "ar" to arrayOf(
            "مهام الخلفية", "يعمل في الخلفية", "جاهز في الخلفية", "نشط",
            "إيقاف مؤقت", "استئناف", "إيقاف", "التحقق من Cloudflare", "تم حفظ ملفات تعريف Cloudflare",
            "إغلاق", "تم النسخ", "اختر الملفات", "اختر المجلد", "اختر هذا المجلد",
            "اختيار", "إلغاء", "التخزين", "محدد SAF غير متوفر - المتصفح المدمج",
            "جار تجهيز الملفات...", "المجلد فارغ"
        ),
        "hi" to arrayOf(
            "बैकग्राउंड कार्य", "बैकग्राउंड में चल रहा है", "बैकग्राउंड में तैयार", "सक्रिय",
            "रोकें", "जारी रखें", "बंद करें", "Cloudflare सत्यापन", "Cloudflare कुकीज़ सहेजी गईं",
            "बंद करें", "कॉपी किया गया", "फ़ाइलें चुनें", "फ़ोल्डर चुनें", "यह फ़ोल्डर चुनें",
            "चुनें", "रद्द करें", "स्टोरेज", "सिस्टम SAF उपलब्ध नहीं - इनबिल्ट ब्राउज़र",
            "फ़ाइलें तैयार हो रही हैं...", "फ़ोल्डर खाली है"
        ),
        "bn" to arrayOf(
            "ব্যাকগ্রাউন্ড কাজ", "ব্যাকগ্রাউন্ডে চলছে", "ব্যাকগ্রাউন্ডে প্রস্তুত", "সক্রিয়",
            "বিরতি", "চালিয়ে যান", "থামান", "Cloudflare যাচাই", "Cloudflare কুকিজ সংরক্ষিত",
            "বন্ধ করুন", "কপি হয়েছে", "ফাইল নির্বাচন", "ফোল্ডার নির্বাচন", "এই ফোল্ডার নির্বাচন",
            "নির্বাচন", "বাতিল", "স্টোরেজ", "সিস্টেম SAF নেই - বিল্ট-ইন ব্রাউজার",
            "ফাইল প্রস্তুত হচ্ছে...", "ফোল্ডার খালি"
        ),
        "ja" to arrayOf(
            "バックグラウンド処理", "バックグラウンドで実行中", "待機中", "実行中",
            "一時停止", "再開", "停止", "Cloudflare認証", "Cloudflare Cookieを保存しました",
            "閉じる", "コピーしました", "ファイルを選択", "フォルダを選択", "このフォルダを選択",
            "選択", "キャンセル", "ストレージ", "SAF非対応のため内蔵ブラウザを使用します",
            "ファイルを準備中...", "フォルダは空です"
        ),
        "zh" to arrayOf(
            "后台任务", "正在后台运行", "后台就绪", "进行中",
            "暂停", "继续", "停止", "Cloudflare 验证", "Cloudflare Cookie 已保存",
            "关闭", "已复制", "选择文件", "选择文件夹", "选择此文件夹",
            "选择", "取消", "存储", "系统 SAF 不可用 - 使用内置浏览器",
            "正在准备文件...", "文件夹为空"
        )
    )

    fun detectOsLang(): String {
        val loc = Locale.getDefault().language.lowercase(Locale.ROOT)
        return when (loc) {
            "de", "en", "es", "fr", "it", "vi", "be", "ru", "uk", "ur", "ar", "hi", "bn", "ja", "zh" -> loc
            "pt" -> "pt-BR"
            else -> "en"
        }
    }

    private fun str(lang: String, idx: Int): String {
        val arr = table[lang] ?: table["en"]!!
        return arr.getOrElse(idx) { table["en"]!![idx] }
    }

    fun bgChannel(lang: String = detectOsLang()) = str(lang, K_BG_CHANNEL)
    fun bgRunning(lang: String = detectOsLang()) = str(lang, K_BG_RUNNING)
    fun bgReady(lang: String = detectOsLang()) = str(lang, K_BG_READY)
    fun bgActive(lang: String = detectOsLang(), count: Int, label: String) = "${str(lang, K_BG_ACTIVE)} ($count): $label"
    fun pause(lang: String = detectOsLang()) = str(lang, K_PAUSE)
    fun resume(lang: String = detectOsLang()) = str(lang, K_RESUME)
    fun stop(lang: String = detectOsLang()) = str(lang, K_STOP)
    fun cfTitle(lang: String = detectOsLang()) = str(lang, K_CF_TITLE)
    fun cfSaved(lang: String = detectOsLang()) = str(lang, K_CF_SAVED)
    fun close(lang: String = detectOsLang()) = str(lang, K_CLOSE)
    fun copied(lang: String = detectOsLang()) = str(lang, K_COPIED)
    fun pickFiles(lang: String = detectOsLang()) = str(lang, K_PICK_FILES)
    fun pickFolder(lang: String = detectOsLang()) = str(lang, K_PICK_FOLDER)
    fun selectHere(lang: String = detectOsLang()) = str(lang, K_SELECT_HERE)
    fun confirm(lang: String = detectOsLang()) = str(lang, K_CONFIRM)
    fun cancel(lang: String = detectOsLang()) = str(lang, K_CANCEL)
    fun storage(lang: String = detectOsLang()) = str(lang, K_STORAGE)
    fun noSafFallback(lang: String = detectOsLang()) = str(lang, K_NO_SAF_FALLBACK)
    fun importing(lang: String = detectOsLang()) = str(lang, K_IMPORTING)
    fun emptyDir(lang: String = detectOsLang()) = str(lang, K_EMPTY_DIR)
}
