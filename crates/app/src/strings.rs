//! Interface texts. Each line has Portuguese, Spanish and English, so the compiler refuses a missing translation.

use std::sync::atomic::{AtomicU8, Ordering};

use atlas_core::settings::Language;

macro_rules! strings {
    ($($key:ident: $pt:literal, $es:literal, $en:literal;)+) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum T { $($key),+ }

        static TABLE: [&[&str]; 3] = [&[$($pt),+], &[$($es),+], &[$($en),+]];

        #[cfg(test)]
        const NAMES: &[&str] = &[$(stringify!($key)),+];
    };
}

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// Language of the interface: the chosen one or, in automatic mode, the one of Windows.
pub fn resolve(l: Language) -> Language {
    if l != Language::Auto {
        return l;
    }
    let mut buf = [0u16; 85];
    let n = unsafe { windows::Win32::Globalization::GetUserDefaultLocaleName(&mut buf) } as usize;
    match Language::from_tag(&String::from_utf16_lossy(&buf[..n.saturating_sub(1)])) {
        Language::Auto => Language::En,
        l => l,
    }
}

pub fn set_language(l: Language) {
    let i = match resolve(l) {
        Language::Es => 1,
        Language::En => 2,
        _ => 0,
    };
    CURRENT.store(i, Ordering::Relaxed);
}

pub fn language() -> Language {
    [Language::Pt, Language::Es, Language::En][CURRENT.load(Ordering::Relaxed) as usize]
}

/// Name of a language in itself: whoever is lost in another one looks for it.
pub fn native_name(l: Language) -> &'static str {
    match l {
        Language::Auto => native_name(resolve(l)),
        Language::Pt => "Português",
        Language::Es => "Español",
        Language::En => "English",
    }
}

pub fn t(k: T) -> &'static str {
    TABLE[CURRENT.load(Ordering::Relaxed) as usize][k as usize]
}

/// Text with `{name}` replaced.
pub fn tf(k: T, args: &[(&str, &str)]) -> String {
    let mut s = t(k).to_owned();
    for (n, v) in args {
        s = s.replace(&format!("{{{n}}}"), v);
    }
    s
}

strings! {
    // Navigation and window
    NavCapture: "Capturar", "Capturar", "Capture";
    NavRecent: "Recentes", "Recientes", "Recent";
    NavHotkeys: "Atalhos", "Atajos", "Shortcuts";
    NavPreferences: "Preferências", "Preferencias", "Preferences";
    NavUpdates: "Atualizações", "Actualizaciones", "Updates";
    NavOrganization: "Organização", "Organización", "Organization";
    NavAbout: "Sobre", "Acerca de", "About";
    Minimize: "Minimizar", "Minimizar", "Minimize";
    Maximize: "Maximizar", "Maximizar", "Maximize";
    Restore: "Restaurar", "Restaurar", "Restore";
    Close: "Fechar", "Cerrar", "Close";
    LanguageTip: "Idioma / Language", "Idioma / Language", "Language / Idioma";
    ThemeToggle: "Alternar tema claro e escuro", "Alternar tema claro y oscuro", "Switch between light and dark";
    UpdateReady: "Versão {v} disponível", "Versión {v} disponible", "Version {v} available";
    UpdateInstalling: "Atualizando para a {v}…", "Actualizando a la {v}…", "Updating to {v}…";
    Managed: "Gerenciado pela sua organização", "Administrado por su organización", "Managed by your organization";

    // Capture page
    HeroTitle: "Capture, marque e compartilhe", "Capture, marque y comparta", "Capture, mark up and share";
    HeroText: "Selecione a área, anote com setas, passos e texto, e cole onde quiser.", "Seleccione el área, anote con flechas, pasos y texto, y pegue donde quiera.", "Select an area, add arrows, steps and text, then paste it anywhere.";
    NewCapture: "Nova captura", "Nueva captura", "New capture";
    RepeatLast: "Repetir última área", "Repetir última área", "Repeat last area";
    ModeRegion: "Área", "Área", "Area";
    ModeWindow: "Janela", "Ventana", "Window";
    ModeMonitor: "Tela", "Pantalla", "Screen";
    ModeFull: "Todas as telas", "Escritorio", "All screens";
    ModeFreeform: "Forma livre", "Forma libre", "Freeform";
    ModeCircular: "Círculo", "Círculo", "Circle";
    ModeRegionText: "Arraste um retângulo", "Arrastre un rectángulo", "Drag a rectangle";
    ModeWindowText: "Clique em uma janela", "Haga clic en una ventana", "Click a window";
    ModeMonitorText: "O monitor do cursor", "El monitor del cursor", "The monitor under the pointer";
    ModeFullText: "Todos os monitores", "Todos los monitores", "Every monitor at once";
    ModeFreeformText: "Contorne com o mouse", "Contornee con el ratón", "Draw around anything";
    ModeCircularText: "Recorte redondo", "Recorte redondo", "Round cutout";
    ToolTextShort: "Texto da tela", "Copiar texto", "Text from screen";
    ToolColor: "Conta-gotas de cor", "Cuentagotas de color", "Color picker";
    ToolPaste: "Editar imagem copiada", "Editar imagen copiada", "Edit copied image";
    AfterCapture: "Depois de capturar", "Después de capturar", "After capturing";
    AfterAnnotate: "Anotar", "Anotar", "Annotate";
    AfterCopy: "Copiar", "Copiar", "Copy";
    AfterSave: "Salvar", "Guardar", "Save";
    AfterEditor: "Editor", "Editor", "Editor";
    Delay: "Atraso", "Retardo", "Delay";
    DelayNone: "Sem", "Sin", "None";
    Seconds: "{n} s", "{n} s", "{n} s";
    IncludeCursor: "Incluir o ponteiro", "Incluir el puntero", "Include the pointer";
    RecentTitle: "Capturas recentes", "Capturas recientes", "Recent captures";
    SeeAll: "Ver todas", "Ver todas", "See all";
    RecentEmptyTitle: "Suas capturas aparecem aqui", "Sus capturas aparecen aquí", "Your captures show up here";
    RecentEmptyText: "Pressione {key} para fazer a primeira.", "Presione {key} para hacer la primera.", "Press {key} to take the first one.";

    // Recent page
    RecentSubtitle: "Capturas desta sessão. Ficam só na memória e somem quando o Atlas é encerrado.", "Capturas de esta sesión. Quedan solo en la memoria y desaparecen al salir de Atlas.", "Captures from this session. They live in memory only and are gone when Atlas exits.";
    OpenFolder: "Abrir pasta", "Abrir carpeta", "Open folder";
    ClearAll: "Limpar", "Limpiar", "Clear";
    Edit: "Editar", "Editar", "Edit";
    Copy: "Copiar", "Copiar", "Copy";
    CopyText: "Copiar texto (OCR)", "Copiar texto (OCR)", "Copy text (OCR)";
    Pin: "Fixar na tela", "Fijar en la pantalla", "Pin to screen";
    SaveAs: "Salvar como…", "Guardar como…", "Save as…";
    Remove: "Remover da lista", "Quitar de la lista", "Remove from list";
    DragHint: "Arraste uma miniatura para o Teams, e-mail ou uma pasta.", "Arrastre una miniatura a Teams, al correo o a una carpeta.", "Drag a thumbnail into Teams, an e-mail or a folder.";

    // Shortcuts page
    HotkeysSubtitle: "Clique em um campo e pressione a nova combinação. Backspace deixa sem atalho.", "Haga clic en un campo y presione la nueva combinación. Retroceso lo deja sin atajo.", "Click a field and press the new combination. Backspace removes the shortcut.";
    PressKeys: "Pressione as teclas…", "Presione las teclas…", "Press the keys…";
    GroupPrint: "Tecla Print Screen", "Tecla Imprimir pantalla", "Print Screen key";
    PrintReplace: "Capturar com a tecla Print Screen", "Capturar con la tecla Imprimir pantalla", "Capture with the Print Screen key";
    PrintReplaceText: "Abre o Atlas no lugar da Ferramenta de Captura do Windows.", "Abre Atlas en lugar de la Herramienta Recortes de Windows.", "Opens Atlas instead of the Windows Snipping Tool.";
    PrintFallback: "Compatibilidade com notebooks", "Compatibilidad con portátiles", "Laptop compatibility";
    PrintFallbackText: "Reconhece Fn + Print e teclados que só avisam ao soltar a tecla.", "Reconoce Fn + Impr y teclados que solo avisan al soltar la tecla.", "Understands Fn + Print and keyboards that only report the key when released.";
    PrintForce: "Print Screen sempre captura", "Imprimir pantalla siempre captura", "Print Screen always captures";
    PrintForceText: "Mesmo quando o atalho principal é outra combinação.", "Aunque el atajo principal sea otra combinación.", "Even when the main shortcut is a different combination.";
    PrintWinShiftS: "Capturar também com Win + Shift + S", "Capturar también con Win + Mayús + S", "Also capture with Win + Shift + S";
    PrintWinShiftSText: "Para notebooks em que Fn + Print envia essa combinação.", "Para portátiles en los que Fn + Impr envía esa combinación.", "For laptops where Fn + Print sends that combination.";
    GroupCapture: "Captura", "Captura", "Capture";
    HkPrimary: "Atalho principal", "Atajo principal", "Main shortcut";
    HkPrimaryText: "Abre a captura no modo padrão.", "Abre la captura en el modo predeterminado.", "Opens the capture in the default mode.";
    HkRegion: "Capturar uma área", "Capturar un área", "Capture an area";
    HkWindow: "Capturar uma janela", "Capturar una ventana", "Capture a window";
    HkMonitor: "Capturar uma tela", "Capturar una pantalla", "Capture one screen";
    HkFull: "Capturar todas as telas", "Capturar todas las pantallas", "Capture all screens";
    HkFreeform: "Capturar em forma livre", "Capturar en forma libre", "Capture a freeform area";
    HkCircular: "Capturar em círculo", "Capturar en círculo", "Capture a circle";
    HkRepeat: "Repetir a última área", "Repetir la última área", "Repeat the last area";
    HkDelayed: "Capturar com atraso", "Capturar con retardo", "Capture with a delay";
    HkOcr: "Copiar texto da tela", "Copiar texto de la pantalla", "Copy text from the screen";
    HkColor: "Conta-gotas de cor", "Cuentagotas de color", "Color picker";
    HkOpen: "Abrir esta janela", "Abrir esta ventana", "Open this window";
    HkDuplicate: "Atalho repetido: só uma das ações vai funcionar.", "Atajo repetido: solo una de las acciones funcionará.", "Duplicate shortcut: only one of the actions will work.";
    HkUnsafe: "Use Ctrl, Alt ou Win junto com letras e números.", "Use Ctrl, Alt o Win junto con letras y números.", "Use Ctrl, Alt or Win together with letters and digits.";
    HkTaken: "Outro programa já usa este atalho.", "Otro programa ya usa este atajo.", "Another program already uses this shortcut.";
    KeyboardProfile: "Perfil do teclado", "Perfil del teclado", "Keyboard profile";
    KeyboardProfileText: "Aplica um conjunto pronto de atalhos.", "Aplica un conjunto listo de atajos.", "Applies a ready-made set of shortcuts.";
    ProfileDesktop: "Teclado completo", "Teclado completo", "Full keyboard";
    ProfileFn: "Notebook com Fn + Print", "Portátil con Fn + Impr", "Laptop with Fn + Print";
    ProfileNoPrint: "Notebook sem Print", "Portátil sin Impr", "Laptop without Print";
    ProfileCustom: "Personalizado", "Personalizado", "Custom";
    KeyTest: "Teste sua tecla", "Pruebe su tecla", "Test your key";
    KeyTestText: "Veja o que o Windows recebe quando você pressiona Print ou Fn + Print.", "Vea lo que recibe Windows cuando presiona Impr o Fn + Impr.", "See what Windows receives when you press Print or Fn + Print.";
    KeyTestStart: "Testar", "Probar", "Test";
    KeyTestStop: "Parar", "Detener", "Stop";
    KeyTestWaiting: "Pressione a tecla agora…", "Presione la tecla ahora…", "Press the key now…";
    KeyTestSeen: "Recebido: {key}", "Recibido: {key}", "Received: {key}";
    RestoreHotkeys: "Restaurar atalhos padrão", "Restaurar atajos predeterminados", "Restore default shortcuts";

    // Preferences
    PrefSubtitle: "Tudo é aplicado na hora.", "Todo se aplica al instante.", "Changes apply right away.";
    TabCapture: "Captura", "Captura", "Capture";
    TabFiles: "Arquivos", "Archivos", "Files";
    TabMarkup: "Anotações", "Anotaciones", "Markup";
    TabLook: "Aparência", "Apariencia", "Appearance";
    TabSystem: "Sistema", "Sistema", "System";
    DefaultMode: "Modo padrão", "Modo predeterminado", "Default mode";
    DefaultModeText: "Usado pelo atalho principal e pelo ícone da bandeja.", "Usado por el atajo principal y por el icono de la bandeja.", "Used by the main shortcut and by the tray icon.";
    AfterText: "Segure Ctrl ao soltar o mouse para copiar direto, ou Alt para anotar.", "Mantenga Ctrl al soltar el ratón para copiar directo, o Alt para anotar.", "Hold Ctrl when releasing the mouse to copy right away, or Alt to annotate.";
    AfterAnnotateLong: "Mostrar as ferramentas de anotação", "Mostrar las herramientas de anotación", "Show the markup tools";
    AfterCopyLong: "Copiar e terminar", "Copiar y terminar", "Copy and finish";
    AfterSaveLong: "Salvar, copiar e terminar", "Guardar, copiar y terminar", "Save, copy and finish";
    AfterEditorLong: "Abrir no editor", "Abrir en el editor", "Open in the editor";
    DelayText: "Tempo para abrir um menu ou uma dica antes da captura.", "Tiempo para abrir un menú o una sugerencia antes de la captura.", "Time to open a menu or a tooltip before the capture.";
    IncludeCursorText: "Desenha o ponteiro do mouse na imagem.", "Dibuja el puntero del ratón en la imagen.", "Draws the mouse pointer in the picture.";
    ShowLoupe: "Lupa de precisão", "Lupa de precisión", "Precision loupe";
    ShowLoupeText: "Amplia os pixels e mostra a cor sob o cursor.", "Amplía los píxeles y muestra el color bajo el cursor.", "Magnifies the pixels and shows the color under the pointer.";
    ShowGuides: "Linhas guia", "Líneas guía", "Guide lines";
    ShowGuidesText: "Cruz que atravessa a tela durante a seleção.", "Cruz que atraviesa la pantalla durante la selección.", "Crosshair across the screen while selecting.";
    PlaySound: "Som ao capturar", "Sonido al capturar", "Capture sound";
    PlaySoundText: "Um clique discreto quando a captura termina.", "Un clic discreto cuando termina la captura.", "A discreet click when the capture is done.";
    ShowCard: "Miniatura depois da captura", "Miniatura después de la captura", "Thumbnail after the capture";
    ShowCardText: "Cartão no canto da tela para editar, arrastar, fixar ou abrir a pasta.", "Tarjeta en la esquina para editar, arrastrar, fijar o abrir la carpeta.", "Card in the corner to edit, drag, pin or open the folder.";
    AutoCopy: "Copiar automaticamente", "Copiar automáticamente", "Copy automatically";
    AutoCopyText: "Toda captura concluída vai para a área de transferência.", "Cada captura terminada va al portapapeles.", "Every finished capture goes to the clipboard.";
    AutoSave: "Salvar automaticamente", "Guardar automáticamente", "Save automatically";
    AutoSaveText: "Guarda uma cópia de cada captura na pasta abaixo.", "Guarda una copia de cada captura en la carpeta de abajo.", "Keeps a copy of every capture in the folder below.";
    Folder: "Pasta", "Carpeta", "Folder";
    FolderText: "Aceita variáveis do Windows, como %OneDrive%.", "Acepta variables de Windows, como %OneDrive%.", "Accepts Windows variables such as %OneDrive%.";
    Choose: "Escolher…", "Elegir…", "Choose…";
    FileName: "Nome do arquivo", "Nombre del archivo", "File name";
    FileNameText: "Exemplo: {name}", "Ejemplo: {name}", "Example: {name}";
    Format: "Formato", "Formato", "Format";
    FormatText: "PNG abre em qualquer lugar. WebP também não perde qualidade e ocupa menos. JPEG é o menor, com perda.", "PNG se abre en cualquier lugar. WebP tampoco pierde calidad y ocupa menos. JPEG es el más pequeño, con pérdida.", "PNG opens anywhere. WebP is also lossless and smaller. JPEG is the smallest, with some loss.";
    Quality: "Qualidade", "Calidad", "Quality";
    QualityText: "Vale para o formato JPEG.", "Se aplica al formato JPEG.", "Applies to the JPEG format.";
    StrokeColor: "Cor das anotações", "Color de las anotaciones", "Annotation color";
    StrokeColorText: "Setas, formas, textos e números. A última cor que você usar fica guardada aqui.", "Flechas, formas, textos y números. El último color que use queda guardado aquí.", "Arrows, shapes, texts and numbers. The last color you use is kept here.";
    StrokeWidth: "Espessura das linhas", "Grosor de las líneas", "Line thickness";
    StrokeWidthText: "Setas, formas e caneta. A última que você usar também fica guardada.", "Flechas, formas y lápiz. El último que use también queda guardado.", "Arrows, shapes and pen. The last one you use is also kept.";
    StepStart: "Primeiro número dos passos", "Primer número de los pasos", "First step number";
    StepStartText: "Útil para continuar um tutorial de outra captura.", "Útil para continuar un tutorial de otra captura.", "Handy to continue a tutorial from another capture.";
    BlurStrength: "Intensidade dos efeitos", "Intensidad de los efectos", "Effect strength";
    BlurStrengthText: "Desfocar e pixelar. Para dados sigilosos prefira a tarja, que não pode ser revertida.", "Desenfocar y pixelar. Para datos sensibles prefiera la franja, que no se puede revertir.", "Blur and pixelate. For sensitive data prefer the redaction bar, which cannot be reversed.";
    DimStrength: "Escurecimento do foco", "Oscurecimiento del foco", "Spotlight dimming";
    FrameDefault: "Moldura de apresentação", "Marco de presentación", "Presentation frame";
    FrameDefaultText: "Aplica fundo, margem e sombra a cada nova captura no editor.", "Aplica fondo, margen y sombra a cada nueva captura en el editor.", "Adds a background, margin and shadow to each new capture in the editor.";
    FrameBackdrop: "Fundo da moldura", "Fondo del marco", "Frame background";
    Watermark: "Marca d'água", "Marca de agua", "Watermark";
    WatermarkText: "Carimba um texto no canto de cada captura.", "Estampa un texto en la esquina de cada captura.", "Stamps a text in the corner of every capture.";
    WatermarkTemplate: "Texto da marca d'água", "Texto de la marca de agua", "Watermark text";
    LanguageLabel: "Idioma", "Idioma", "Language";
    LanguageAuto: "Igual ao Windows", "Igual que Windows", "Same as Windows";
    Theme: "Tema", "Tema", "Theme";
    ThemeSystem: "Windows", "Windows", "Windows";
    ThemeLight: "Claro", "Claro", "Light";
    ThemeDark: "Escuro", "Oscuro", "Dark";
    Accent: "Cor de destaque", "Color de énfasis", "Accent color";
    AccentCustom: "Outra cor (#RRGGBB)", "Otro color (#RRGGBB)", "Another color (#RRGGBB)";
    GroupIdentity: "Identidade", "Identidad", "Identity";
    BrandName: "Seu nome ou empresa", "Su nombre o empresa", "Your name or company";
    BrandNameText: "Aparece no topo e pode ser usado no nome dos arquivos e na marca d'água.", "Aparece arriba y puede usarse en el nombre de los archivos y en la marca de agua.", "Shown at the top; can be used in file names and in the watermark.";
    BrandSubtitle: "Linha abaixo do nome", "Línea debajo del nombre", "Line below the name";
    BrandLogo: "Logotipo", "Logotipo", "Logo";
    BrandLogoText: "PNG, JPEG ou ICO guardado neste computador, com até 5 MB.", "PNG, JPEG o ICO guardado en este equipo, de hasta 5 MB.", "PNG, JPEG or ICO stored on this computer, up to 5 MB.";
    LogoRefused: "Esta imagem não pode ser usada", "Esta imagen no se puede usar", "This picture cannot be used";
    SupportLabel: "Botão de ajuda", "Botón de ayuda", "Help button";
    SupportLabelText: "Texto e link mostrados no menu lateral.", "Texto y enlace mostrados en el menú lateral.", "Text and link shown in the side menu.";
    StartWithWindows: "Abrir com o Windows", "Abrir con Windows", "Start with Windows";
    StartWithWindowsText: "Os atalhos funcionam assim que você entra.", "Los atajos funcionan en cuanto inicia sesión.", "Shortcuts work as soon as you sign in.";
    StartHidden: "Abrir só na bandeja", "Abrir solo en la bandeja", "Start in the tray only";
    StartHiddenText: "Quando o Windows inicia, esta janela não aparece.", "Cuando Windows se inicia, esta ventana no aparece.", "This window does not open when Windows starts.";
    CloseToTray: "Continuar ativo ao fechar a janela", "Seguir activo al cerrar la ventana", "Keep running when this window closes";
    CloseToTrayText: "O Atlas fica na bandeja e os atalhos continuam funcionando.", "Atlas queda en la bandeja y los atajos siguen funcionando.", "Atlas stays in the tray and the shortcuts keep working.";
    TrayVisible: "Ícone sempre visível", "Icono siempre visible", "Icon always visible";
    TrayVisibleText: "Mantém o Atlas fora do menu de ícones ocultos.", "Mantiene Atlas fuera del menú de iconos ocultos.", "Keeps Atlas out of the hidden icons menu.";
    TrayClick: "Clique no ícone da bandeja", "Clic en el icono de la bandeja", "Click on the tray icon";
    TrayCapture: "Fazer uma captura", "Hacer una captura", "Take a capture";
    TrayOpen: "Abrir esta janela", "Abrir esta ventana", "Open this window";
    TrayOcr: "Copiar texto da tela", "Copiar texto de la pantalla", "Copy text from the screen";
    TrayRepeat: "Repetir a última área", "Repetir la última área", "Repeat the last area";
    ResetAll: "Restaurar tudo", "Restaurar todo", "Restore everything";
    ResetAllText: "Volta todas as preferências e atalhos ao padrão.", "Vuelve todas las preferencias y atajos a los valores predeterminados.", "Puts every preference and shortcut back to its default.";
    ResetConfirm: "Restaurar todas as preferências?", "¿Restaurar todas las preferencias?", "Restore all preferences?";
    ResetConfirmText: "Atalhos, aparência e opções de captura voltam ao padrão. As imagens salvas não são alteradas.", "Los atajos, la apariencia y las opciones de captura vuelven a los valores predeterminados. Las imágenes guardadas no cambian.", "Shortcuts, appearance and capture options go back to their defaults. Saved pictures are not touched.";
    Cancel: "Cancelar", "Cancelar", "Cancel";
    RestoreAction: "Restaurar", "Restaurar", "Restore";

    // Updates
    UpdatesSubtitle: "O Atlas se atualiza sozinho, sem janelas nem perguntas.", "Atlas se actualiza solo, sin ventanas ni preguntas.", "Atlas updates itself, with no windows and no questions.";
    UpToDate: "Você está na versão mais recente", "Tiene la versión más reciente", "You have the latest version";
    UpdateChecking: "Procurando uma versão nova…", "Buscando una versión nueva…", "Looking for a new version…";
    UpdateFound: "A versão {v} está pronta para instalar", "La versión {v} está lista para instalar", "Version {v} is ready to install";
    UpdateFoundAuto: "Será instalada quando você não estiver usando o Atlas.", "Se instalará cuando no esté usando Atlas.", "It will be installed when you are not using Atlas.";
    UpdateDownloading: "Baixando a versão {v}", "Descargando la versión {v}", "Downloading version {v}";
    UpdateApplying: "Instalando a versão {v}", "Instalando la versión {v}", "Installing version {v}";
    UpdateApplyingText: "O Atlas fecha e volta sozinho para a bandeja em alguns segundos.", "Atlas se cierra y vuelve solo a la bandeja en unos segundos.", "Atlas closes and comes back to the tray by itself in a few seconds.";
    UpdateDelayedText: "Está demorando mais que o normal. Você pode continuar usando o Atlas: ele fecha e volta sozinho quando o Windows terminar.", "Está tardando más de lo normal. Puede seguir usando Atlas: se cierra y vuelve solo cuando Windows termine.", "This is taking longer than usual. You can go on using Atlas: it closes and comes back by itself when Windows is ready.";
    UpdateInPlace: "A versão {v} está pronta", "La versión {v} está lista", "Version {v} is ready";
    UpdateInPlaceText: "Ela abre assim que você fechar as janelas do Atlas.", "Se abre en cuanto cierre las ventanas de Atlas.", "It opens as soon as you close the windows of Atlas.";
    UpdateWaiting: "A versão {v} é a próxima da fila", "La versión {v} es la siguiente", "Version {v} is next in line";
    UpdateWaitingText: "Outro programa precisa terminar antes. O Atlas continua aberto e se atualiza em seguida.", "Antes tiene que terminar otro programa. Atlas sigue abierto y se actualiza a continuación.", "Another program has to finish first. Atlas stays open and updates right after it.";
    UpdateAfterRestart: "A versão {v} já está instalada", "La versión {v} ya está instalada", "Version {v} is already installed";
    UpdateAfterRestartText: "Ela entra em uso quando o Windows for reiniciado. Até lá, esta continua funcionando.", "Empieza a usarse cuando se reinicie Windows. Hasta entonces, esta sigue funcionando.", "It comes into use when Windows restarts. Until then, this one keeps working.";
    UpdateFailed: "Não foi possível atualizar", "No fue posible actualizar", "The update did not work";
    UpdateRefused: "A permissão do Windows foi recusada.", "Se rechazó el permiso de Windows.", "The Windows permission was refused.";
    UpdateBroken: "A versão {v} não abriu neste computador. A anterior foi mantida.", "La versión {v} no se abrió en este equipo. Se mantuvo la anterior.", "Version {v} did not open on this computer. The previous one was kept.";
    UpdateCheckFailed: "Não foi possível verificar agora", "No fue posible verificar ahora", "Could not check right now";
    UpdateOff: "As atualizações estão desligadas", "Las actualizaciones están desactivadas", "Updates are turned off";
    UpdateIdle: "Atualizações automáticas ligadas", "Actualizaciones automáticas activadas", "Automatic updates are on";
    UpdateManaged: "Atualizações gerenciadas pela sua organização", "Actualizaciones administradas por su organización", "Updates managed by your organization";
    UpdateManagedText: "O departamento de TI decide quando este programa muda de versão.", "El departamento de TI decide cuándo este programa cambia de versión.", "Your IT department decides when this program changes version.";
    InstalledVersion: "Versão instalada: {v}", "Versión instalada: {v}", "Installed version: {v}";
    LastChecked: "Última verificação: {when}", "Última verificación: {when}", "Last checked: {when}";
    CheckNow: "Verificar agora", "Verificar ahora", "Check now";
    InstallNow: "Atualizar agora", "Actualizar ahora", "Update now";
    RestartNow: "Reiniciar o Atlas", "Reiniciar Atlas", "Restart Atlas";
    TryAgain: "Tentar de novo", "Intentar de nuevo", "Try again";
    WhatsNew: "Ver novidades", "Ver novedades", "What's new";
    UpdateMode: "Quando houver uma versão nova", "Cuando haya una versión nueva", "When there is a new version";
    UpdateModeAuto: "Instalar em silêncio", "Instalar en silencio", "Install silently";
    UpdateModeNotify: "Só avisar", "Solo avisar", "Only tell me";
    UpdateModeManual: "Só quando eu verificar", "Solo cuando yo verifique", "Only when I check";
    UpdateModeOff: "Nunca procurar", "Nunca buscar", "Never look";
    UpdateEvery: "Procurar a cada", "Buscar cada", "Look every";
    Hours: "{n} horas", "{n} horas", "{n} hours";
    Days: "{n} dias", "{n} días", "{n} days";
    OneDay: "1 dia", "1 día", "1 day";
    SafeTitle: "Verificada antes de instalar", "Verificada antes de instalar", "Checked before it is installed";
    SafeText: "Cada pacote é baixado por HTTPS e só é instalado se a soma SHA-256 publicada conferir.", "Cada paquete se descarga por HTTPS y solo se instala si coincide la suma SHA-256 publicada.", "Every package comes over HTTPS and is only installed when the published SHA-256 sum matches.";
    QuietTitle: "Espera você terminar", "Espera a que termine", "Waits until you are done";
    QuietText: "Nada é instalado com uma captura, um editor ou uma imagem fixada abertos.", "Nada se instala con una captura, un editor o una imagen fijada abiertos.", "Nothing is installed while a capture, an editor or a pinned picture is open.";
    FromOne: "Este é o Atlas 2. Suas preferências e seus atalhos vieram junto.", "Este es Atlas 2. Sus preferencias y sus atajos siguen aquí.", "This is Atlas 2. Your preferences and shortcuts came along.";
    Updated: "Atlas atualizado para a versão {v}", "Atlas actualizado a la versión {v}", "Atlas was updated to version {v}";

    // Organization
    OrgSubtitle: "Políticas aplicadas pela TI, proteção do aplicativo e diagnóstico.", "Políticas aplicadas por TI, protección de la aplicación y diagnóstico.", "Policies set by IT, application protection and diagnostics.";
    Policies: "Políticas em vigor", "Políticas en vigor", "Policies in effect";
    PoliciesNone: "Nenhuma política neste computador. Todas as opções estão livres.", "Ninguna política en este equipo. Todas las opciones están libres.", "No policies on this computer. Every option is free to change.";
    PolicySuggested: "Pode ser mudado", "Se puede cambiar", "Can be changed";
    PolicyUnknown: "Nome desconhecido", "Nombre desconocido", "Unknown name";
    PolicyMachine: "Computador", "Equipo", "Computer";
    PolicyUser: "Usuário", "Usuario", "User";
    Protection: "Proteção", "Protección", "Protection";
    PreventExit: "Sem opção de sair", "Sin opción de salir", "No way to exit";
    PreventExitText: "Remove Sair do menu da bandeja.", "Quita Salir del menú de la bandeja.", "Removes Exit from the tray menu.";
    Watchdog: "Reabrir se for encerrado", "Reabrir si se cierra", "Reopen if it is ended";
    WatchdogText: "Um segundo processo traz o Atlas de volta.", "Un segundo proceso trae Atlas de vuelta.", "A second process brings Atlas back.";
    Dacl: "Dificultar o encerramento", "Dificultar el cierre", "Harder to end";
    DaclText: "Bloqueia o fim da tarefa para usuários sem privilégio de administrador.", "Bloquea finalizar la tarea a usuarios sin privilegios de administrador.", "Blocks ending the task for people without administrator rights.";
    Diagnostics: "Diagnóstico", "Diagnóstico", "Diagnostics";
    DiagnosticsText: "Copia um relatório sem dados pessoais para enviar ao suporte.", "Copia un informe sin datos personales para enviar al soporte.", "Copies a report without personal data to send to support.";
    CopyReport: "Copiar relatório", "Copiar informe", "Copy report";
    InstallHere: "Instalar neste computador", "Instalar en este equipo", "Install on this computer";
    InstallHereText: "Cria uma cópia fixa só para você, sem pedir administrador.", "Crea una copia fija solo para usted, sin pedir administrador.", "Makes a permanent copy just for you, without asking for an administrator.";
    Install: "Instalar", "Instalar", "Install";

    // About
    AboutTagline: "Captura de tela com anotações, texto e código QR, feita para Windows 10 e 11.", "Captura de pantalla con anotaciones, texto y código QR, hecha para Windows 10 y 11.", "Screen capture with markup, text and QR codes, made for Windows 10 and 11.";
    AboutVersion: "Versão {v} · 64 bits · Licença MIT", "Versión {v} · 64 bits · Licencia MIT", "Version {v} · 64-bit · MIT license";
    AboutCreator: "Criado por", "Creado por", "Created by";
    AboutBio: "Especialista em Microsoft 365, Intune, segurança e automação Windows. Fundador da Jornada 365.", "Especialista en Microsoft 365, Intune, seguridad y automatización de Windows. Fundador de Jornada 365.", "Microsoft 365, Intune, security and Windows automation specialist. Founder of Jornada 365.";
    AboutCommunity: "Conhecimento prático e ferramentas gratuitas para Microsoft 365, Intune e Windows corporativo.", "Conocimiento práctico y herramientas gratuitas para Microsoft 365, Intune y Windows corporativo.", "Hands-on knowledge and free tools for Microsoft 365, Intune and Windows at work.";
    AboutSource: "Código-fonte", "Código fuente", "Source code";
    AboutSourceText: "Aberto, com licença MIT. Sugestões e correções são bem-vindas.", "Abierto, con licencia MIT. Sugerencias y correcciones son bienvenidas.", "Open, under the MIT license. Suggestions and fixes are welcome.";
    AboutPrivacy: "Privacidade", "Privacidad", "Privacy";
    AboutPrivacyText: "Tudo acontece no seu computador. O Atlas só usa a internet para procurar atualizações.", "Todo sucede en su equipo. Atlas solo usa internet para buscar actualizaciones.", "Everything happens on your computer. Atlas only goes online to look for updates.";
    OpenLink: "Abrir", "Abrir", "Open";

    // Markup tools
    ToolSelect: "Selecionar", "Seleccionar", "Select";
    ToolArrow: "Seta", "Flecha", "Arrow";
    ToolRect: "Retângulo", "Rectángulo", "Rectangle";
    ToolEllipse: "Elipse", "Elipse", "Ellipse";
    ToolLine: "Linha", "Línea", "Line";
    ToolPen: "Caneta", "Lápiz", "Pen";
    ToolMarker: "Marca-texto", "Resaltador", "Highlighter";
    ToolTextTool: "Texto", "Texto", "Text";
    ToolStep: "Passos numerados", "Pasos numerados", "Numbered steps";
    ToolBlur: "Desfocar", "Desenfocar", "Blur";
    ToolPixelate: "Pixelar", "Pixelar", "Pixelate";
    ToolRedact: "Tarja (esconder)", "Franja (ocultar)", "Redact";
    ToolSpot: "Foco de luz", "Foco de luz", "Spotlight";
    ToolRuler: "Régua", "Regla", "Ruler";
    ColorName: "Cor {c}", "Color {c}", "Color {c}";
    Thickness: "Espessura", "Grosor", "Thickness";
    Strength: "Intensidade", "Intensidad", "Strength";
    DragToHide: "Arraste sobre o que quer esconder", "Arrastre sobre lo que quiere ocultar", "Drag over what you want to hide";
    DragToHighlight: "Arraste sobre o que quer destacar", "Arrastre sobre lo que quiere destacar", "Drag over what you want to highlight";
    Fill: "Preencher", "Rellenar", "Fill";
    FillText: "Com fundo", "Con fondo", "With background";
    StartAt: "Começar em", "Empezar en", "Start at";
    Undo: "Desfazer", "Deshacer", "Undo";
    Redo: "Refazer", "Rehacer", "Redo";

    DuplicateItem: "Duplicar", "Duplicar", "Duplicate";
    DeleteItem: "Excluir", "Eliminar", "Delete";
    ToFront: "Trazer para a frente", "Traer al frente", "Bring to front";
    ToBack: "Enviar para trás", "Enviar al fondo", "Send to back";
    Pictures: "Imagens", "Imágenes", "Pictures";

    // Capture overlay
    OverlayRegion: "Arraste para selecionar ou clique em uma janela", "Arrastre para seleccionar o haga clic en una ventana", "Drag to select, or click a window";
    OverlayWindow: "Clique na janela que quer capturar", "Haga clic en la ventana que quiere capturar", "Click the window you want to capture";
    OverlayMonitor: "Clique na tela que quer capturar", "Haga clic en la pantalla que quiere capturar", "Click the screen you want to capture";
    OverlayFreeform: "Contorne o que quer capturar", "Contornee lo que quiere capturar", "Draw around what you want to capture";
    OverlayCircular: "Arraste um círculo. Shift deixa perfeito", "Arrastre un círculo. Mayús lo hace perfecto", "Drag a circle. Shift makes it perfect";
    OverlayText: "Arraste sobre o texto que quer copiar", "Arrastre sobre el texto que quiere copiar", "Drag over the text you want to copy";
    EscCancels: "Esc cancela", "Esc cancela", "Esc cancels";
    LastRegion: "Última área", "Última área", "Last area";
    ColorCopied: "Cor {c} copiada", "Color {c} copiado", "Color {c} copied";
    SaveFile: "Salvar", "Guardar", "Save";
    OpenEditor: "Abrir no editor", "Abrir en el editor", "Open in the editor";
    ReadText: "Copiar texto (OCR)", "Copiar texto (OCR)", "Copy text (OCR)";
    ReadCode: "Ler QR Code ou código de barras", "Leer código QR o de barras", "Read QR code or barcode";
    ReadCodeShort: "Ler QR Code", "Leer código QR", "Read QR code";
    KeyC: "C copia a cor", "C copia el color", "C copies the color";

    // Editor
    EditorTitle: "Editor", "Editor", "Editor";
    Crop: "Recortar", "Recortar", "Crop";
    CropApply: "Aplicar recorte", "Aplicar recorte", "Apply crop";
    CropHint: "Ajuste as bordas e pressione Enter", "Ajuste los bordes y presione Enter", "Adjust the edges and press Enter";
    Frame: "Moldura", "Marco", "Frame";
    FrameNone: "Sem moldura", "Sin marco", "No frame";
    Margin: "Margem", "Margen", "Margin";
    Corners: "Cantos", "Esquinas", "Corners";
    FrameShadow: "Sombra", "Sombra", "Shadow";
    WindowBar: "Barra de janela", "Barra de ventana", "Window bar";
    Zoom: "Zoom", "Zoom", "Zoom";
    ZoomFit: "Ajustar à janela", "Ajustar a la ventana", "Fit to window";
    TextFound: "Texto encontrado", "Texto encontrado", "Text found";
    CodeFound: "Código encontrado", "Código encontrado", "Code found";
    OpenAddress: "Abrir endereço", "Abrir dirección", "Open address";
    StyleTitle: "Estilo", "Estilo", "Style";
    DiscardTitle: "Fechar sem salvar?", "¿Cerrar sin guardar?", "Close without saving?";
    DiscardText: "As anotações desta imagem ainda não foram copiadas nem salvas.", "Las anotaciones de esta imagen aún no se copiaron ni guardaron.", "The markup on this picture has not been copied or saved yet.";
    DiscardClose: "Fechar", "Cerrar", "Close";
    CopyClose: "Copiar e fechar", "Copiar y cerrar", "Copy and close";
    EscAgain: "Mais uma vez para descartar as anotações", "Una vez más para descartar las anotaciones", "Once more to discard the markup";

    // Results
    CaptureCopied: "Captura copiada", "Captura copiada", "Capture copied";
    CaptureSaved: "Captura salva", "Captura guardada", "Capture saved";
    CaptureReady: "Captura pronta", "Captura lista", "Capture ready";
    SavedAs: "Salva em {path}", "Guardada en {path}", "Saved to {path}";
    SaveFailed: "Não foi possível salvar: {why}", "No fue posible guardar: {why}", "Could not save: {why}";
    CopyFailed: "A área de transferência está em uso por outro programa. Tente de novo.", "El portapapeles está en uso por otro programa. Inténtelo de nuevo.", "The clipboard is in use by another program. Try again.";
    TextCopied: "Texto copiado", "Texto copiado", "Text copied";
    TextNone: "Nenhum texto foi encontrado nesta imagem", "No se encontró texto en esta imagen", "No text was found in this picture";
    TextUnavailable: "O reconhecimento de texto do Windows não está instalado para o seu idioma. Adicione o idioma nas Configurações do Windows.", "El reconocimiento de texto de Windows no está instalado para su idioma. Agregue el idioma en la Configuración de Windows.", "Windows text recognition is not installed for your language. Add the language in Windows Settings.";
    CodeNone: "Nenhum código foi encontrado nesta imagem", "No se encontró ningún código en esta imagen", "No code was found in this picture";
    CodeCopied: "Conteúdo do código copiado", "Contenido del código copiado", "Code content copied";
    PasteNone: "Não há imagem na área de transferência", "No hay ninguna imagen en el portapapeles", "There is no picture on the clipboard";
    ReportCopied: "Relatório copiado", "Informe copiado", "Report copied";
    NoLastRegion: "Ainda não há uma área para repetir", "Todavía no hay un área para repetir", "There is no area to repeat yet";
    CaptureFailed: "O Windows não permitiu capturar a tela agora", "Windows no permitió capturar la pantalla ahora", "Windows did not allow a screen capture right now";
    FirstRun: "Tudo pronto. Use {key} para capturar quando quiser.", "Todo listo. Use {key} para capturar cuando quiera.", "All set. Press {key} to capture whenever you like.";
    UpdateCard: "Instale quando quiser: o Atlas fecha e volta sozinho em instantes.", "Instálela cuando quiera: Atlas se cierra y vuelve solo en instantes.", "Install it whenever you like: Atlas closes and comes back by itself in a moment.";
    ExitBusy: "Há edições abertas que ainda não foram salvas", "Hay ediciones abiertas que aún no se guardaron", "There are open edits that have not been saved yet";
    PinsBusy: "Feche antes as capturas fixadas na tela", "Cierre antes las capturas fijadas en la pantalla", "Close the captures pinned to the screen first";
    PinsBusyText: "Elas não voltam sozinhas e se perderiam. Copie o que quiser guardar.", "No vuelven solas y se perderían. Copie lo que quiera conservar.", "They do not come back by themselves and would be lost. Copy what you want to keep.";
    InstallFailed: "Não foi possível instalar: {why}", "No fue posible instalar: {why}", "Could not install: {why}";
    FileGone: "O arquivo não está mais na pasta", "El archivo ya no está en la carpeta", "The file is no longer in the folder";
    OpenFile: "Mostrar na pasta", "Mostrar en la carpeta", "Show in folder";

    // Pinned picture, color picker and countdown
    PinTop: "Sempre no topo", "Siempre visible", "Always on top";
    PinReset: "Tamanho original", "Tamaño original", "Original size";
    PinClose: "Fechar", "Cerrar", "Close";
    PickHint: "Clique copia #HEX  ·  Botão direito copia RGB  ·  Esc cancela", "Clic copia #HEX  ·  Botón derecho copia RGB  ·  Esc cancela", "Click copies #HEX  ·  Right click copies RGB  ·  Esc cancels";
    CountdownTitle: "Capturando em", "Capturando en", "Capturing in";
    CountdownSkip: "Capturar agora", "Capturar ahora", "Capture now";

    // Preferences, while their file is out of reach
    AwayTitle: "Suas preferências ainda não puderam ser lidas", "Sus preferencias aún no se han podido leer", "Your preferences could not be read yet";
    AwayText: "Outro programa está usando o arquivo, ou a rede em que ele fica ainda não respondeu. Por enquanto valem as opções padrão. O que você mudar aqui será mantido.", "Otro programa está usando el archivo, o la red en la que está aún no ha respondido. Por ahora valen las opciones predeterminadas. Lo que cambie aquí se conservará.", "Another program is using the file, or the network where it is has not answered yet. For now the default options are used. What you change here will be kept.";

    // Tray menu
    TrayDelayed: "Capturar com atraso", "Capturar con retardo", "Capture with a delay";
    TrayUpdate: "Atualizar para a versão {v}", "Actualizar a la versión {v}", "Update to version {v}";
    TrayExit: "Sair do Atlas", "Salir de Atlas", "Exit Atlas";
    TrayProtected: "Mantido ativo pela sua organização", "Mantenido activo por su organización", "Kept running by your organization";
    Support: "Suporte", "Soporte", "Support";
    TrayTip: "Atlas ScreenShot — {key} para capturar", "Atlas ScreenShot — {key} para capturar", "Atlas ScreenShot — {key} to capture";

    // Command line
    SettingsHeld: "Outro programa está usando o arquivo de preferências. Tente de novo.", "Otro programa está usando el archivo de preferencias. Inténtelo de nuevo.", "Another program is using the file of the preferences. Try again.";
    Help: "\
--capture [Region|Window|Monitor|FullScreen|Freeform|Circular]
                          captura agora (sem o modo, usa o das preferências)
  --background            abre só o ícone ao lado do relógio
  --quit                  fecha a cópia aberta
  --update [--silent]     procura e instala uma versão nova
  --install [--silent] [--desktop]
                          instala só para você, sem administrador
  --uninstall             remove a instalação feita com --install
  --language [pt-BR|es-ES|en-US|Auto]
                          troca o idioma, sem abrir nada
  --start-with-windows [on|off]
                          abrir ou não junto com o Windows, sem abrir nada
  --status                diagnóstico em JSON
  --version               número da versão", "\
--capture [Region|Window|Monitor|FullScreen|Freeform|Circular]
                          captura ahora (sin el modo, usa el de las preferencias)
  --background            abre solo el icono junto al reloj
  --quit                  cierra la copia abierta
  --update [--silent]     busca e instala una versión nueva
  --install [--silent] [--desktop]
                          instala solo para usted, sin administrador
  --uninstall             quita la instalación hecha con --install
  --language [pt-BR|es-ES|en-US|Auto]
                          cambia el idioma, sin abrir nada
  --start-with-windows [on|off]
                          abrir o no junto con Windows, sin abrir nada
  --status                diagnóstico en JSON
  --version               número de la versión", "\
--capture [Region|Window|Monitor|FullScreen|Freeform|Circular]
                          captures now (without a mode, uses the one of the preferences)
  --background            only opens the icon beside the clock
  --quit                  closes the open copy
  --update [--silent]     looks for a new version and installs it
  --install [--silent] [--desktop]
                          installs it only for you, without an administrator
  --uninstall             removes what --install installed
  --language [pt-BR|es-ES|en-US|Auto]
                          changes the language, without opening anything
  --start-with-windows [on|off]
                          opens with Windows or not, without opening anything now
  --status                diagnosis in JSON
  --version               number of the version";
}

#[cfg(test)]
mod tests {
    use super::*;

    fn placeholders(s: &str) -> Vec<&str> {
        let mut v: Vec<&str> = s.split('{').skip(1).filter_map(|p| p.split('}').next()).collect();
        v.sort_unstable();
        v
    }

    #[test]
    fn translations_have_the_same_placeholders() {
        for (i, name) in NAMES.iter().enumerate() {
            let p = placeholders(TABLE[0][i]);
            assert_eq!(p, placeholders(TABLE[1][i]), "{name} (es)");
            assert_eq!(p, placeholders(TABLE[2][i]), "{name} (en)");
            for l in TABLE {
                assert!(!l[i].trim().is_empty(), "{name} is empty");
                assert_eq!(l[i], l[i].trim(), "{name} has extra spaces");
            }
        }
    }

    /// What nobody shows would go on being translated for nothing.
    #[test]
    fn every_text_is_shown_somewhere() {
        fn read(folder: &std::path::Path, all: &mut String) {
            for e in std::fs::read_dir(folder).unwrap().flatten() {
                match e.path() {
                    p if p.is_dir() => read(&p, all),
                    p => all.push_str(&std::fs::read_to_string(p).unwrap()),
                }
            }
        }
        let mut code = String::new();
        read(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut code);
        let letters = |s: &str| s.chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>();
        let used: std::collections::HashSet<_> = code.split("T::").skip(1).map(letters).collect();
        let gone: Vec<_> = NAMES.iter().filter(|n| !used.contains(**n)).collect();
        assert!(gone.is_empty(), "{gone:?}");
    }

    #[test]
    fn replaces_placeholders() {
        assert_eq!(tf(T::Seconds, &[("n", "3")]), "3 s");
    }
}
