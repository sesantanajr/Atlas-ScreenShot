// Every policy, in one place: names, values, limits and texts. The templates and the reference come from here:
//   node tools/policies/generate.mjs
// Texts in Portuguese, Spanish and English, in this order. A policy never changes its name, its values or its meaning.

/// Fields of the policies that are more than on and off. `example` is what the reference shows and the tests apply.
const list = (value, label, items, more) => ({ kind: "enum", value, label, items, ...more });
const text = (value, label, max, more) => ({ kind: "text", value, label, max, ...more });
const number = (value, label, min, max, start, more) => ({ kind: "decimal", value, label, min, max, start, ...more });
const check = (value, label) => ({ kind: "boolean", value, label });
/// The same word in every language.
const same = (s) => [s, s, s];

export const categories = {
  CaptureHotkeys: {
    title: ["Captura e atalhos", "Captura y atajos", "Capture and shortcuts"],
    about: [
      "Tecla Print Screen, atalhos, modo de captura e o que acontece depois de capturar.",
      "Tecla Imprimir pantalla, atajos, modo de captura y qué ocurre después de capturar.",
      "Print Screen key, shortcuts, capture mode and what happens after a capture.",
    ],
  },
  AppearanceLanguage: {
    title: ["Aparência e idioma", "Apariencia e idioma", "Appearance and language"],
    about: [
      "Idioma, tema, cor de destaque e o que aparece durante a seleção.",
      "Idioma, tema, color de énfasis y lo que aparece durante la selección.",
      "Language, theme, accent color and what shows up during the selection.",
    ],
  },
  StartupStorage: {
    title: ["Início e arquivos", "Inicio y archivos", "Startup and files"],
    about: [
      "Início com o Windows, área de transferência, pasta, nome e formato dos arquivos.",
      "Inicio con Windows, portapapeles, carpeta, nombre y formato de los archivos.",
      "Start with Windows, clipboard, folder, name and format of the files.",
    ],
  },
  AnnotationsGovernance: {
    title: ["Anotações e proteção de dados", "Anotaciones y protección de datos", "Markup and data protection"],
    about: [
      "Marca d'água, bloqueio de salvar em disco, leitura de texto e códigos, e estilo das anotações.",
      "Marca de agua, bloqueo de guardar en disco, lectura de texto y códigos, y estilo de las anotaciones.",
      "Watermark, blocking of saving to disk, reading of text and codes, and style of the markup.",
    ],
  },
  UpdatesMaintenance: {
    title: ["Atualizações", "Actualizaciones", "Updates"],
    about: [
      "Se o Atlas se atualiza sozinho, com que frequência procura e de onde baixa. Defina estas políticas no computador: quem instala é uma tarefa do sistema, que não lê as políticas do usuário.",
      "Si Atlas se actualiza solo, con qué frecuencia busca y de dónde descarga. Defina estas directivas en el equipo: quien instala es una tarea del sistema, que no lee las directivas del usuario.",
      "Whether Atlas updates itself, how often it looks and where it downloads from. Set these policies for the computer: a task of the system does the installation, and it does not read the policies of the user.",
    ],
  },
  SecurityPersistence: {
    title: ["Manter o Atlas sempre ativo", "Mantener Atlas siempre activo", "Keep Atlas always running"],
    about: [
      "Impede que a pessoa feche o Atlas e o traz de volta se ele for encerrado. Desligar o Windows, sair da conta e atualizar o Atlas nunca são bloqueados.",
      "Impide que la persona cierre Atlas y lo trae de vuelta si se cierra. Apagar Windows, cerrar la sesión y actualizar Atlas nunca se bloquean.",
      "Keeps people from closing Atlas and brings it back when it is ended. Shutting Windows down, signing out and updating Atlas are never blocked.",
    ],
  },
  EnterpriseBranding: {
    title: ["Marca e interface", "Marca e interfaz", "Branding and interface"],
    about: [
      "Nome e logotipo da empresa, botão de suporte e partes da janela que podem ser escondidas.",
      "Nombre y logotipo de la empresa, botón de soporte y partes de la ventana que se pueden ocultar.",
      "Name and logo of the company, support button and parts of the window that can be hidden.",
    ],
  },
};

const colors = [
  ["#3B82F6", "Accent_AtlasBlue", ["Azul", "Azul", "Blue"]],
  ["#06B6D4", "Accent_JornadaCyan", ["Ciano", "Cian", "Cyan"]],
  ["#D99B26", "Accent_TitanGold", ["Dourado", "Dorado", "Gold"]],
  ["#10B981", "Accent_Emerald", ["Esmeralda", "Esmeralda", "Emerald"]],
  ["#8B5CF6", "Accent_Violet", ["Violeta", "Violeta", "Violet"]],
  ["#EF4444", "Accent_Crimson", ["Vermelho", "Rojo", "Red"]],
  ["#F43F5E", "Accent_Rose", ["Rosa", "Rosa", "Rose"]],
  ["#6366F1", "Accent_Indigo", ["Índigo", "Índigo", "Indigo"]],
  ["#F97316", "Accent_Coral", ["Laranja", "Naranja", "Orange"]],
  ["#64748B", "Accent_Slate", ["Cinza", "Gris", "Gray"]],
].map(([hex, id, names]) => [hex, id, names.map((n) => `${n} (${hex})`)]);

/// `suggest`: it also exists as a default value, which the person can change. `on`, `off` and `unset` say what happens in
/// each state; the ones with fields only need `unset`.
export const policies = [
  {
    name: "PolicyEnforcementMode",
    title: ["O que as políticas significam", "Qué significan las directivas", "What the policies mean"],
    about: [
      "Decide se as políticas desta pasta são obrigatórias. Para escolher opção por opção, deixe em Obrigatório e use também a pasta “Valores padrão (a pessoa pode mudar)”.",
      "Decide si las directivas de esta carpeta son obligatorias. Para elegir opción por opción, deje Obligatorio y use también la carpeta “Valores predeterminados (la persona puede cambiarlos)”.",
      "Decides whether the policies of this folder are mandatory. To choose option by option, leave it as Mandatory and also use the folder “Default values (people can change them)”.",
    ],
    more: [
      "Com Valor padrão, continuam obrigatórios os atalhos, a proteção e o que não tem opção no programa, como impedir salvar em disco. Quem abre o Atlas pela primeira vez leva consigo os valores que pode mudar: eles ficam mesmo depois que a política sai.",
      "Con Valor predeterminado, siguen siendo obligatorios los atajos, la protección y lo que no tiene opción en el programa, como impedir guardar en disco. Quien abre Atlas por primera vez se queda con los valores que puede cambiar, incluso después de retirar la directiva.",
      "With Default value, the shortcuts, the protection and what has no option in the program, such as blocking saving to disk, are still mandatory. Whoever opens Atlas for the first time keeps the values that they can change, even after the policy goes away.",
    ],
    unset: ["Vale Obrigatório.", "Se aplica Obligatorio.", "Mandatory is used."],
    fields: [
      list("PolicyEnforcementMode", ["As políticas são:", "Las directivas son:", "The policies are:"], [
        [0, "Opt_Enforced", ["Obrigatório: a pessoa não muda o que a política define", "Obligatorio: la persona no cambia lo que define la directiva", "Mandatory: people cannot change what a policy defines"]],
        [1, "Opt_SeedDefaults", ["Valor padrão: a pessoa pode mudar, menos atalhos, proteção e bloqueios", "Valor predeterminado: la persona puede cambiarlo, menos atajos, protección y bloqueos", "Default value: people can change it, except shortcuts, protection and blocks"]],
        [2, "Opt_EnforcedLockedUi", ["Quiosque: obrigatório, e a janela só mostra a página de captura", "Quiosco: obligatorio, y la ventana solo muestra la página de captura", "Kiosk: mandatory, and the window only shows the capture page"]],
      ], { example: 0 }),
    ],
  },

  // Capture and shortcuts
  {
    name: "ForcePrintScreenKey",
    category: "CaptureHotkeys",
    suggest: true,
    title: ["Print Screen sempre abre o Atlas", "Imprimir pantalla siempre abre Atlas", "Print Screen always opens Atlas"],
    about: [
      "A tecla Print Screen abre o Atlas mesmo quando o atalho principal é outro.",
      "La tecla Imprimir pantalla abre Atlas aunque el atajo principal sea otro.",
      "The Print Screen key opens Atlas even when the main shortcut is another one.",
    ],
    more: [
      "É a política que faz do Atlas o programa de captura do computador: a opção que devolve a tecla ao Windows fica travada, e o Atlas desliga de novo a captura do próprio Windows na tecla Print Screen se alguém a ligar em Configurações › Acessibilidade › Teclado.",
      "Es la directiva que convierte a Atlas en el programa de captura del equipo: la opción que devuelve la tecla a Windows queda bloqueada, y Atlas vuelve a desactivar la captura del propio Windows en la tecla Imprimir pantalla si alguien la activa en Configuración › Accesibilidad › Teclado.",
      "This is the policy that makes Atlas the capture program of the computer: the option that gives the key back to Windows is locked, and Atlas turns the capture of Windows itself on the Print Screen key off again when somebody turns it on in Settings › Accessibility › Keyboard.",
    ],
    on: ["Print Screen é sempre do Atlas.", "Imprimir pantalla siempre es de Atlas.", "Print Screen always belongs to Atlas."],
    off: [
      "Print Screen só abre o Atlas quando é o atalho principal ou quando a política “Capturar com a tecla Print Screen” está habilitada.",
      "Imprimir pantalla solo abre Atlas cuando es el atajo principal o cuando la directiva “Capturar con la tecla Imprimir pantalla” está habilitada.",
      "Print Screen only opens Atlas when it is the main shortcut or when the policy “Capture with the Print Screen key” is enabled.",
    ],
    unset: ["Cada pessoa decide. Vem desligado.", "Cada persona decide. Viene desactivado.", "Each person decides. It comes turned off."],
  },
  {
    name: "ReplacePrintScreen",
    category: "CaptureHotkeys",
    suggest: true,
    title: ["Capturar com a tecla Print Screen", "Capturar con la tecla Imprimir pantalla", "Capture with the Print Screen key"],
    about: [
      "Decide quem responde à tecla Print Screen: o Atlas ou a Ferramenta de Captura do Windows.",
      "Decide quién responde a la tecla Imprimir pantalla: Atlas o la Herramienta Recortes de Windows.",
      "Decides who answers the Print Screen key: Atlas or the Windows Snipping Tool.",
    ],
    on: ["Print Screen abre o Atlas.", "Imprimir pantalla abre Atlas.", "Print Screen opens Atlas."],
    off: ["Print Screen continua com o Windows.", "Imprimir pantalla sigue siendo de Windows.", "Print Screen stays with Windows."],
    unset: ["Cada pessoa decide. Vem ligado.", "Cada persona decide. Viene activado.", "Each person decides. It comes turned on."],
  },
  {
    name: "InterceptWinShiftS",
    category: "CaptureHotkeys",
    suggest: true,
    title: ["Capturar também com Win + Shift + S", "Capturar también con Win + Mayús + S", "Also capture with Win + Shift + S"],
    about: [
      "Win + Shift + S passa a abrir o Atlas no lugar da Ferramenta de Captura. Muitos notebooks enviam essa combinação quando a pessoa aperta Fn + Print.",
      "Win + Mayús + S pasa a abrir Atlas en lugar de la Herramienta Recortes. Muchos portátiles envían esa combinación cuando la persona pulsa Fn + Impr.",
      "Win + Shift + S opens Atlas instead of the Snipping Tool. Many laptops send that combination when somebody presses Fn + Print.",
    ],
    on: ["Win + Shift + S abre o Atlas.", "Win + Mayús + S abre Atlas.", "Win + Shift + S opens Atlas."],
    off: ["Win + Shift + S continua com o Windows.", "Win + Mayús + S sigue siendo de Windows.", "Win + Shift + S stays with Windows."],
    unset: ["Cada pessoa decide. Vem desligado.", "Cada persona decide. Viene desactivado.", "Each person decides. It comes turned off."],
  },
  {
    name: "AllowPrintScreenFallbacks",
    category: "CaptureHotkeys",
    suggest: true,
    title: ["Compatibilidade da Print Screen com notebooks", "Compatibilidad de Imprimir pantalla con portátiles", "Print Screen compatibility with laptops"],
    about: [
      "Reconhece Fn + Print, Shift + Print e os teclados que só avisam o Windows quando a tecla é solta.",
      "Reconoce Fn + Impr, Mayús + Impr y los teclados que solo avisan a Windows cuando se suelta la tecla.",
      "Understands Fn + Print, Shift + Print and keyboards that only tell Windows when the key is released.",
    ],
    on: ["Essas teclas também abrem o Atlas.", "Esas teclas también abren Atlas.", "Those keys also open Atlas."],
    off: ["Só a combinação exata abre o Atlas.", "Solo la combinación exacta abre Atlas.", "Only the exact combination opens Atlas."],
    unset: ["Cada pessoa decide. Vem ligado.", "Cada persona decide. Viene activado.", "Each person decides. It comes turned on."],
  },
  {
    name: "LockHotkeys",
    category: "CaptureHotkeys",
    title: ["Travar todos os atalhos", "Bloquear todos los atajos", "Lock every shortcut"],
    about: [
      "Ninguém troca os atalhos nem as opções da tecla Print Screen no aplicativo.",
      "Nadie cambia los atajos ni las opciones de la tecla Imprimir pantalla en la aplicación.",
      "Nobody changes the shortcuts or the Print Screen options in the application.",
    ],
    on: [
      "Os atalhos ficam travados: valem os definidos por política e, nos demais, os que já estavam em uso.",
      "Los atajos quedan bloqueados: se aplican los definidos por directiva y, en los demás, los que ya estaban en uso.",
      "The shortcuts are locked: the ones defined by policy are used and, for the others, the ones that were already in use.",
    ],
    off: ["Cada pessoa escolhe os atalhos que nenhuma política define.", "Cada persona elige los atajos que ninguna directiva define.", "Each person chooses the shortcuts that no policy defines."],
    unset: ["O mesmo que Desabilitado.", "Lo mismo que Deshabilitada.", "The same as Disabled."],
  },
  {
    name: "PrimaryPrintHotkey",
    category: "CaptureHotkeys",
    suggest: true,
    title: ["Atalho principal", "Atajo principal", "Main shortcut"],
    about: [
      "Combinação que abre a captura no modo padrão. Escolha na lista ou escreva outra no campo de texto, que vale mais do que a lista. Fn + Print Screen liga também a compatibilidade com notebooks e Win + Shift + S.",
      "Combinación que abre la captura en el modo predeterminado. Elija en la lista o escriba otra en el campo de texto, que vale más que la lista. Fn + Imprimir pantalla activa también la compatibilidad con portátiles y Win + Mayús + S.",
      "Combination that opens the capture in the default mode. Choose it from the list or write another one in the text field, which is worth more than the list. Fn + Print Screen also turns on the laptop compatibility and Win + Shift + S.",
    ],
    unset: ["Cada pessoa decide. Vem com Print Screen.", "Cada persona decide. Viene con Imprimir pantalla.", "Each person decides. It comes with Print Screen."],
    fields: [
      list("PrimaryPrintHotkeyPreset", ["Combinação:", "Combinación:", "Combination:"], [
        ["PrintScreen", "HkPreset_PrintScreen", ["Print Screen (recomendado)", "Imprimir pantalla (recomendado)", "Print Screen (recommended)"]],
        ["Fn+PrintScreen", "HkPreset_FnPrintScreen", ["Fn + Print Screen (notebooks)", "Fn + Imprimir pantalla (portátiles)", "Fn + Print Screen (laptops)"]],
        ["Ctrl+Shift+S", "HkPreset_CtrlShiftS", ["Ctrl + Shift + S", "Ctrl + Mayús + S", "Ctrl + Shift + S"]],
        ["Ctrl+Shift+P", "HkPreset_CtrlShiftP", ["Ctrl + Shift + P", "Ctrl + Mayús + P", "Ctrl + Shift + P"]],
        ["F12", "HkPreset_F12", same("F12")],
        ["F10", "HkPreset_F10", same("F10")],
        ["Alt+PrintScreen", "HkPreset_AltPrint", ["Alt + Print Screen", "Alt + Imprimir pantalla", "Alt + Print Screen"]],
        ["Ctrl+PrintScreen", "HkPreset_CtrlPrint", ["Ctrl + Print Screen", "Ctrl + Imprimir pantalla", "Ctrl + Print Screen"]],
        ["Shift+PrintScreen", "HkPreset_ShiftPrint", ["Shift + Print Screen", "Mayús + Imprimir pantalla", "Shift + Print Screen"]],
        ["Custom", "HkPreset_Custom", ["Outra, escrita no campo abaixo", "Otra, escrita en el campo de abajo", "Another one, written in the field below"]],
      ], { example: "Custom" }),
      text("PrimaryPrintHotkey", ["Outra combinação (opcional, por exemplo Ctrl+Alt+K):", "Otra combinación (opcional, por ejemplo Ctrl+Alt+K):", "Another combination (optional, for example Ctrl+Alt+K):"], 64, { example: "Ctrl+Alt+K" }),
    ],
  },
  {
    name: "SecondaryHotkeys",
    category: "CaptureHotkeys",
    suggest: true,
    title: ["Atalhos de cada ação", "Atajos de cada acción", "Shortcuts of each action"],
    about: [
      "Um campo para cada ação. Escreva as teclas em inglês, com o sinal de mais: Ctrl+Shift+S, Alt+PrintScreen, F9. Um campo em branco não define nada, e a pessoa continua escolhendo aquele atalho. None deixa a ação sem atalho.",
      "Un campo para cada acción. Escriba las teclas en inglés, con el signo más: Ctrl+Shift+S, Alt+PrintScreen, F9. Un campo en blanco no define nada, y la persona sigue eligiendo ese atajo. None deja la acción sin atajo.",
      "One field for each action. Write the keys with the plus sign: Ctrl+Shift+S, Alt+PrintScreen, F9. An empty field defines nothing, and people go on choosing that shortcut. None leaves the action without a shortcut.",
    ],
    unset: ["Cada pessoa decide. Vêm com os valores que já aparecem nos campos.", "Cada persona decide. Vienen con los valores que ya aparecen en los campos.", "Each person decides. They come with the values already shown in the fields."],
    fields: [
      text("RegionHotkey", ["Capturar uma área:", "Capturar un área:", "Capture an area:"], 64, { start: "Ctrl+Shift+S" }),
      text("CircularHotkey", ["Capturar em círculo:", "Capturar en círculo:", "Capture a circle:"], 64, { start: "Ctrl+Shift+C" }),
      text("FreeformHotkey", ["Capturar em forma livre:", "Capturar en forma libre:", "Capture a freeform area:"], 64, { start: "Ctrl+Shift+L" }),
      text("RepeatLastRegionHotkey", ["Repetir a última área:", "Repetir la última área:", "Repeat the last area:"], 64, { start: "Ctrl+Shift+R" }),
      text("WindowHotkey", ["Capturar uma janela:", "Capturar una ventana:", "Capture a window:"], 64, { start: "Alt+PrintScreen" }),
      text("MonitorHotkey", ["Capturar uma tela:", "Capturar una pantalla:", "Capture one screen:"], 64, { start: "Ctrl+Alt+PrintScreen" }),
      text("FullScreenHotkey", ["Capturar todas as telas:", "Capturar todas las pantallas:", "Capture all screens:"], 64, { start: "Ctrl+PrintScreen" }),
      text("DelayedCaptureHotkey", ["Capturar com atraso:", "Capturar con retardo:", "Capture with a delay:"], 64, { start: "Ctrl+Shift+D" }),
      text("QuickOcrHotkey", ["Copiar texto da tela:", "Copiar texto de la pantalla:", "Copy text from the screen:"], 64, { start: "Ctrl+Shift+O" }),
      text("ColorPickerHotkey", ["Conta-gotas de cor:", "Cuentagotas de color:", "Color picker:"], 64, { start: "Ctrl+Shift+P" }),
      text("OpenAppHotkey", ["Abrir a janela do Atlas:", "Abrir la ventana de Atlas:", "Open the window of Atlas:"], 64, { start: "Ctrl+Shift+A" }),
    ],
  },
  {
    name: "DefaultCaptureMode",
    category: "CaptureHotkeys",
    suggest: true,
    title: ["Modo de captura padrão", "Modo de captura predeterminado", "Default capture mode"],
    about: [
      "Modo usado pelo atalho principal e pelo clique no ícone da bandeja.",
      "Modo que usan el atajo principal y el clic en el icono de la bandeja.",
      "Mode used by the main shortcut and by a click on the tray icon.",
    ],
    unset: ["Cada pessoa decide. Vem com Área.", "Cada persona decide. Viene con Área.", "Each person decides. It comes with Area."],
    fields: [
      list("DefaultCaptureMode", ["Modo:", "Modo:", "Mode:"], [
        ["Region", "Mode_Region", ["Área", "Área", "Area"]],
        ["Circular", "Mode_Circular", ["Círculo", "Círculo", "Circle"]],
        ["Window", "Mode_Window", ["Janela", "Ventana", "Window"]],
        ["Monitor", "Mode_Monitor", ["Uma tela", "Una pantalla", "One screen"]],
        ["FullScreen", "Mode_FullScreen", ["Todas as telas", "Todas las pantallas", "All screens"]],
        ["Freeform", "Mode_Freeform", ["Forma livre", "Forma libre", "Freeform"]],
      ], { example: "Window" }),
    ],
  },
  {
    name: "DefaultDelaySeconds",
    category: "CaptureHotkeys",
    suggest: true,
    title: ["Atraso antes da captura", "Retardo antes de la captura", "Delay before the capture"],
    about: [
      "Segundos de espera antes de cada captura, de 0 a 30. Dá tempo de abrir um menu que precisa aparecer na imagem.",
      "Segundos de espera antes de cada captura, de 0 a 30. Da tiempo de abrir un menú que debe aparecer en la imagen.",
      "Seconds to wait before each capture, from 0 to 30. It gives time to open a menu that has to be in the picture.",
    ],
    unset: ["Cada pessoa decide. Vem com 0.", "Cada persona decide. Viene con 0.", "Each person decides. It comes with 0."],
    fields: [number("DefaultDelaySeconds", ["Segundos (0 a 30):", "Segundos (0 a 30):", "Seconds (0 to 30):"], 0, 30, 0, { example: 3 })],
  },
  {
    name: "PostCaptureWorkflow",
    category: "CaptureHotkeys",
    suggest: true,
    title: ["O que acontece depois de selecionar", "Qué ocurre después de seleccionar", "What happens after the selection"],
    about: [
      "O que o Atlas faz quando a pessoa solta o mouse.",
      "Lo que hace Atlas cuando la persona suelta el ratón.",
      "What Atlas does when the mouse button is released.",
    ],
    unset: ["Cada pessoa decide. Vem com as ferramentas de anotação.", "Cada persona decide. Viene con las herramientas de anotación.", "Each person decides. It comes with the markup tools."],
    fields: [
      list("PostCaptureWorkflow", ["Ação:", "Acción:", "Action:"], [
        ["Annotate", "Wf_Annotate", ["Mostrar as ferramentas de anotação", "Mostrar las herramientas de anotación", "Show the markup tools"]],
        ["QuickCopy", "Wf_QuickCopy", ["Copiar e terminar", "Copiar y terminar", "Copy and finish"]],
        ["QuickSaveAndCopy", "Wf_QuickSaveAndCopy", ["Salvar, copiar e terminar", "Guardar, copiar y terminar", "Save, copy and finish"]],
        ["OpenStudio", "Wf_OpenStudio", ["Abrir no editor", "Abrir en el editor", "Open in the editor"]],
      ], { example: "QuickCopy" }),
    ],
  },
  {
    name: "IncludeCursor",
    category: "CaptureHotkeys",
    suggest: true,
    since: "2.0.2",
    title: ["Incluir o ponteiro do mouse", "Incluir el puntero del ratón", "Include the mouse pointer"],
    about: [
      "Desenha o ponteiro do mouse na imagem. Útil para tutoriais.",
      "Dibuja el puntero del ratón en la imagen. Útil para tutoriales.",
      "Draws the mouse pointer in the picture. Handy for tutorials.",
    ],
    on: ["O ponteiro aparece nas capturas.", "El puntero aparece en las capturas.", "The pointer shows in the captures."],
    off: ["O ponteiro nunca aparece.", "El puntero nunca aparece.", "The pointer never shows."],
    unset: ["Cada pessoa decide. Vem desligado.", "Cada persona decide. Viene desactivado.", "Each person decides. It comes turned off."],
  },
  {
    name: "ShowNotifications",
    category: "CaptureHotkeys",
    suggest: true,
    since: "2.0.2",
    title: ["Miniatura depois da captura", "Miniatura después de la captura", "Thumbnail after the capture"],
    about: [
      "Cartão no canto da tela para editar, arrastar, fixar ou abrir a pasta. Os avisos de erro aparecem sempre.",
      "Tarjeta en la esquina de la pantalla para editar, arrastrar, fijar o abrir la carpeta. Los avisos de error aparecen siempre.",
      "Card in the corner of the screen to edit, drag, pin or open the folder. Error messages always show.",
    ],
    on: ["O cartão aparece depois de cada captura.", "La tarjeta aparece después de cada captura.", "The card shows after each capture."],
    off: ["A captura termina sem aviso.", "La captura termina sin aviso.", "The capture ends without a message."],
    unset: ["Cada pessoa decide. Vem ligado.", "Cada persona decide. Viene activado.", "Each person decides. It comes turned on."],
  },

  // Appearance and language
  {
    name: "AppLanguage",
    category: "AppearanceLanguage",
    suggest: true,
    title: ["Idioma do aplicativo", "Idioma de la aplicación", "Language of the application"],
    about: [
      "Idioma das janelas, dos menus e das mensagens do Atlas.",
      "Idioma de las ventanas, los menús y los mensajes de Atlas.",
      "Language of the windows, menus and messages of Atlas.",
    ],
    unset: ["Cada pessoa decide. Vem igual ao idioma do Windows.", "Cada persona decide. Viene igual que el idioma de Windows.", "Each person decides. It comes in the language of Windows."],
    fields: [
      list("AppLanguage", ["Idioma:", "Idioma:", "Language:"], [
        ["Auto", "Lang_Auto", ["Igual ao Windows", "Igual que Windows", "Same as Windows"]],
        ["pt-BR", "Lang_PtBr", ["Português (Brasil)", "Portugués (Brasil)", "Portuguese (Brazil)"]],
        ["es-ES", "Lang_EsEs", ["Espanhol", "Español", "Spanish"]],
        ["en-US", "Lang_EnUs", ["Inglês", "Inglés", "English"]],
      ], { example: ["pt-BR", "es-ES", "en-US"] }),
    ],
  },
  {
    name: "AppThemeMode",
    category: "AppearanceLanguage",
    suggest: true,
    title: ["Tema claro ou escuro", "Tema claro u oscuro", "Light or dark theme"],
    about: ["Tema das janelas do Atlas.", "Tema de las ventanas de Atlas.", "Theme of the windows of Atlas."],
    unset: ["Cada pessoa decide. Vem igual ao Windows.", "Cada persona decide. Viene igual que Windows.", "Each person decides. It comes like Windows."],
    fields: [
      list("AppThemeMode", ["Tema:", "Tema:", "Theme:"], [
        ["System", "Theme_System", ["Igual ao Windows", "Igual que Windows", "Same as Windows"]],
        ["Dark", "Theme_Dark", ["Escuro", "Oscuro", "Dark"]],
        ["Light", "Theme_Light", ["Claro", "Claro", "Light"]],
      ], { example: "Dark" }),
    ],
  },
  {
    name: "ThemeAccentColor",
    category: "AppearanceLanguage",
    suggest: true,
    title: ["Cor de destaque", "Color de énfasis", "Accent color"],
    about: [
      "Cor dos botões e das seleções. Escolha na lista ou escreva a cor da empresa em #RRGGBB, que vale mais do que a lista.",
      "Color de los botones y las selecciones. Elija en la lista o escriba el color de la empresa en #RRGGBB, que vale más que la lista.",
      "Color of the buttons and selections. Choose it from the list or write the color of the company as #RRGGBB, which is worth more than the list.",
    ],
    unset: ["Cada pessoa decide. Vem com o azul do Atlas.", "Cada persona decide. Viene con el azul de Atlas.", "Each person decides. It comes with the blue of Atlas."],
    fields: [
      list("ThemeAccentPreset", ["Cor:", "Color:", "Color:"], colors, { example: "#10B981" }),
      text("ThemeAccentColor", ["Outra cor (opcional, por exemplo #2563EB):", "Otro color (opcional, por ejemplo #2563EB):", "Another color (optional, for example #2563EB):"], 16, { example: "#2563EB" }),
    ],
  },
  {
    name: "ShowMagnifierLoupe",
    category: "AppearanceLanguage",
    suggest: true,
    title: ["Lupa durante a seleção", "Lupa durante la selección", "Loupe during the selection"],
    about: ["Amplia os pixels e mostra a cor sob o ponteiro.", "Amplía los píxeles y muestra el color bajo el puntero.", "Magnifies the pixels and shows the color under the pointer."],
    on: ["A lupa aparece.", "La lupa aparece.", "The loupe shows."],
    off: ["A lupa não aparece.", "La lupa no aparece.", "The loupe does not show."],
    unset: ["Cada pessoa decide. Vem ligado.", "Cada persona decide. Viene activado.", "Each person decides. It comes turned on."],
  },
  {
    name: "ShowCrosshairGuides",
    category: "AppearanceLanguage",
    suggest: true,
    title: ["Linhas guia durante a seleção", "Líneas guía durante la selección", "Guide lines during the selection"],
    about: ["Cruz que atravessa a tela e ajuda a alinhar a área.", "Cruz que atraviesa la pantalla y ayuda a alinear el área.", "Crosshair across the screen that helps to align the area."],
    on: ["As linhas aparecem.", "Las líneas aparecen.", "The lines show."],
    off: ["As linhas não aparecem.", "Las líneas no aparecen.", "The lines do not show."],
    unset: ["Cada pessoa decide. Vem ligado.", "Cada persona decide. Viene activado.", "Each person decides. It comes turned on."],
  },
  {
    name: "PlayCaptureSound",
    category: "AppearanceLanguage",
    suggest: true,
    title: ["Som ao capturar", "Sonido al capturar", "Capture sound"],
    about: ["Um clique discreto quando a captura termina.", "Un clic discreto cuando termina la captura.", "A discreet click when the capture is done."],
    on: ["O som toca.", "El sonido se oye.", "The sound plays."],
    off: ["Sem som.", "Sin sonido.", "No sound."],
    unset: ["Cada pessoa decide. Vem desligado.", "Cada persona decide. Viene desactivado.", "Each person decides. It comes turned off."],
  },
  {
    name: "DefaultStudioBackdrop",
    category: "AppearanceLanguage",
    suggest: true,
    title: ["Fundo da moldura no editor", "Fondo del marco en el editor", "Frame background in the editor"],
    about: [
      "Fundo colorido colocado em volta das capturas abertas no editor. Com um fundo definido, a moldura já vem ligada.",
      "Fondo de color puesto alrededor de las capturas abiertas en el editor. Con un fondo definido, el marco ya viene activado.",
      "Colored background around the captures opened in the editor. With a background defined, the frame comes turned on.",
    ],
    unset: ["Cada pessoa decide. Vem sem fundo.", "Cada persona decide. Viene sin fondo.", "Each person decides. It comes without a background."],
    fields: [
      list("DefaultStudioBackdrop", ["Fundo:", "Fondo:", "Background:"], [
        ["None", "StudioBg_None", ["Nenhum", "Ninguno", "None"]],
        ["Obsidian", "StudioBg_Obsidian", ["Obsidian (escuro)", "Obsidian (oscuro)", "Obsidian (dark)"]],
        ["Aurora", "StudioBg_Aurora", ["Aurora (índigo e ciano)", "Aurora (índigo y cian)", "Aurora (indigo and cyan)"]],
        ["Oceanic", "StudioBg_Oceanic", ["Oceanic (azul)", "Oceanic (azul)", "Oceanic (blue)"]],
        ["Emerald", "StudioBg_Emerald", ["Emerald (verde)", "Emerald (verde)", "Emerald (green)"]],
        ["Sunset", "StudioBg_Sunset", ["Sunset (âmbar e vermelho)", "Sunset (ámbar y rojo)", "Sunset (amber and red)"]],
        ["Slate", "StudioBg_Slate", ["Slate (cinza claro)", "Slate (gris claro)", "Slate (light gray)"]],
      ], { example: "Aurora" }),
    ],
  },

  // Startup and files
  {
    name: "StartWithWindows",
    category: "StartupStorage",
    suggest: true,
    title: ["Abrir com o Windows", "Abrir con Windows", "Start with Windows"],
    about: [
      "Os atalhos só funcionam com o Atlas aberto. Com esta opção ele abre sozinho, na bandeja, quando a pessoa entra no Windows.",
      "Los atajos solo funcionan con Atlas abierto. Con esta opción se abre solo, en la bandeja, cuando la persona inicia sesión.",
      "The shortcuts only work while Atlas is open. With this option it opens by itself, in the tray, when somebody signs in.",
    ],
    on: ["O Atlas sempre abre com o Windows.", "Atlas siempre se abre con Windows.", "Atlas always starts with Windows."],
    off: ["O Atlas não abre sozinho, a não ser que a proteção exija.", "Atlas no se abre solo, salvo que la protección lo exija.", "Atlas does not start by itself, unless the protection requires it."],
    unset: ["Cada pessoa decide. Vem ligado.", "Cada persona decide. Viene activado.", "Each person decides. It comes turned on."],
  },
  {
    name: "StartMinimizedInTray",
    category: "StartupStorage",
    suggest: true,
    since: "2.0.2",
    title: ["Abrir só na bandeja", "Abrir solo en la bandeja", "Start in the tray only"],
    about: [
      "Decide se a janela do Atlas aparece quando ele abre junto com o Windows.",
      "Decide si la ventana de Atlas aparece cuando se abre junto con Windows.",
      "Decides whether the window of Atlas shows when it starts with Windows.",
    ],
    on: ["Só o ícone da bandeja aparece.", "Solo aparece el icono de la bandeja.", "Only the tray icon shows."],
    off: ["A janela também abre.", "La ventana también se abre.", "The window also opens."],
    unset: ["Cada pessoa decide. Vem ligado.", "Cada persona decide. Viene activado.", "Each person decides. It comes turned on."],
  },
  {
    name: "CloseToTray",
    category: "StartupStorage",
    suggest: true,
    since: "2.0.2",
    title: ["Continuar ativo ao fechar a janela", "Seguir activo al cerrar la ventana", "Keep running when the window closes"],
    about: [
      "Fechar a janela deixa o Atlas na bandeja, com os atalhos funcionando. As políticas de proteção já exigem isso.",
      "Cerrar la ventana deja Atlas en la bandeja, con los atajos funcionando. Las directivas de protección ya lo exigen.",
      "Closing the window leaves Atlas in the tray, with the shortcuts working. The protection policies already require it.",
    ],
    on: ["O Atlas continua na bandeja.", "Atlas sigue en la bandeja.", "Atlas stays in the tray."],
    off: [
      "Fechar a janela encerra o Atlas, e a pessoa não pode ligar “Sem opção de sair”.",
      "Cerrar la ventana cierra Atlas, y la persona no puede activar “Sin opción de salir”.",
      "Closing the window ends Atlas, and people cannot turn on “No way to exit”.",
    ],
    unset: ["Cada pessoa decide. Vem ligado.", "Cada persona decide. Viene activado.", "Each person decides. It comes turned on."],
  },
  {
    name: "AutoCopyToClipboard",
    category: "StartupStorage",
    suggest: true,
    title: ["Copiar automaticamente", "Copiar automáticamente", "Copy automatically"],
    about: ["Toda captura concluída vai para a área de transferência.", "Cada captura terminada va al portapapeles.", "Every finished capture goes to the clipboard."],
    on: ["A captura já fica pronta para colar.", "La captura queda lista para pegar.", "The capture is ready to paste."],
    off: ["A pessoa copia quando quiser.", "La persona copia cuando quiera.", "People copy it when they want to."],
    unset: ["Cada pessoa decide. Vem ligado.", "Cada persona decide. Viene activado.", "Each person decides. It comes turned on."],
  },
  {
    name: "AutoSaveCaptures",
    category: "StartupStorage",
    suggest: true,
    title: ["Salvar automaticamente", "Guardar automáticamente", "Save automatically"],
    about: [
      "Guarda uma cópia de cada captura na pasta definida em “Pasta das capturas”.",
      "Guarda una copia de cada captura en la carpeta definida en “Carpeta de las capturas”.",
      "Keeps a copy of every capture in the folder defined in “Folder of the captures”.",
    ],
    on: ["Toda captura vira um arquivo.", "Cada captura se convierte en un archivo.", "Every capture becomes a file."],
    off: ["Só vira arquivo o que a pessoa salvar.", "Solo se guarda lo que la persona guarde.", "Only what people save becomes a file."],
    unset: ["Cada pessoa decide. Vem desligado.", "Cada persona decide. Viene desactivado.", "Each person decides. It comes turned off."],
  },
  {
    name: "DefaultSaveFolder",
    category: "StartupStorage",
    suggest: true,
    title: ["Pasta das capturas", "Carpeta de las capturas", "Folder of the captures"],
    about: [
      "Onde os arquivos são salvos. Aceita variáveis do Windows, por exemplo %OneDriveCommercial%\\Capturas.",
      "Dónde se guardan los archivos. Acepta variables de Windows, por ejemplo %OneDriveCommercial%\\Capturas.",
      "Where the files are saved. It accepts Windows variables, for example %OneDriveCommercial%\\Captures.",
    ],
    more: [
      "É a pasta do salvamento automático e a que se abre em “Salvar como”. Nessa janela, a pessoa ainda pode escolher outra.",
      "Es la carpeta del guardado automático y la que se abre en “Guardar como”. En esa ventana, la persona todavía puede elegir otra.",
      "It is the folder of automatic saving and the one that “Save as” opens. In that window, people can still choose another one.",
    ],
    unset: ["Cada pessoa decide. Vem com %USERPROFILE%\\Pictures\\Atlas ScreenShot.", "Cada persona decide. Viene con %USERPROFILE%\\Pictures\\Atlas ScreenShot.", "Each person decides. It comes with %USERPROFILE%\\Pictures\\Atlas ScreenShot."],
    fields: [
      text("DefaultSaveFolder", ["Pasta:", "Carpeta:", "Folder:"], 260, { start: "%USERPROFILE%\\Pictures\\Atlas ScreenShot", example: "%OneDriveCommercial%\\Capturas" }),
    ],
  },
  {
    name: "DefaultFileNamePattern",
    category: "StartupStorage",
    suggest: true,
    title: ["Nome dos arquivos", "Nombre de los archivos", "Name of the files"],
    about: [
      "Modelo do nome, sem a extensão. O Atlas troca {company}, {user}, {machine}, {date}, {time} e {seq} pelos valores do momento.",
      "Modelo del nombre, sin la extensión. Atlas reemplaza {company}, {user}, {machine}, {date}, {time} y {seq} por los valores del momento.",
      "Pattern of the name, without the extension. Atlas replaces {company}, {user}, {machine}, {date}, {time} and {seq} with the values of the moment.",
    ],
    more: [
      "É o nome do salvamento automático e o que “Salvar como” sugere. Nessa janela, a pessoa ainda pode escrever outro.",
      "Es el nombre del guardado automático y el que sugiere “Guardar como”. En esa ventana, la persona todavía puede escribir otro.",
      "It is the name of automatic saving and the one that “Save as” suggests. In that window, people can still write another one.",
    ],
    unset: ["Cada pessoa decide. Vem com o nome do Atlas, a data e a hora.", "Cada persona decide. Viene con el nombre de Atlas, la fecha y la hora.", "Each person decides. It comes with the name of Atlas, the date and the time."],
    fields: [
      text("DefaultFileNamePattern", ["Modelo do nome:", "Modelo del nombre:", "Pattern of the name:"], 120, { start: "{company}_{date}_{time}_{seq}", example: "{company}_{user}_{date}_{time}" }),
    ],
  },
  {
    name: "DefaultImageFormat",
    category: "StartupStorage",
    suggest: true,
    title: ["Formato da imagem", "Formato de la imagen", "Picture format"],
    about: [
      "PNG abre em qualquer lugar. WebP também não perde qualidade e ocupa menos. JPEG é o menor, com perda.",
      "PNG se abre en cualquier lugar. WebP tampoco pierde calidad y ocupa menos. JPEG es el más pequeño, con pérdida.",
      "PNG opens anywhere. WebP is also lossless and smaller. JPEG is the smallest, with some loss.",
    ],
    more: [
      "É o formato do salvamento automático e o que “Salvar como” sugere. Nessa janela, a pessoa ainda pode escolher outro.",
      "Es el formato del guardado automático y el que sugiere “Guardar como”. En esa ventana, la persona todavía puede elegir otro.",
      "It is the format of automatic saving and the one that “Save as” suggests. In that window, people can still choose another one.",
    ],
    unset: ["Cada pessoa decide. Vem com PNG.", "Cada persona decide. Viene con PNG.", "Each person decides. It comes with PNG."],
    fields: [
      list("DefaultImageFormat", ["Formato:", "Formato:", "Format:"], [
        ["PNG", "Fmt_PNG", same("PNG")],
        ["WEBP", "Fmt_WEBP", same("WebP")],
        ["JPEG", "Fmt_JPEG", same("JPEG")],
        ["BMP", "Fmt_BMP", same("BMP")],
      ], { example: "WEBP" }),
    ],
  },
  {
    name: "JpegQuality",
    category: "StartupStorage",
    suggest: true,
    title: ["Qualidade do JPEG", "Calidad del JPEG", "JPEG quality"],
    about: ["De 50 a 100. Só vale para arquivos JPEG.", "De 50 a 100. Solo se aplica a los archivos JPEG.", "From 50 to 100. It only applies to JPEG files."],
    unset: ["Cada pessoa decide. Vem com 94.", "Cada persona decide. Viene con 94.", "Each person decides. It comes with 94."],
    fields: [number("JpegQuality", ["Qualidade (50 a 100):", "Calidad (50 a 100):", "Quality (50 to 100):"], 50, 100, 94, { example: 90 })],
  },

  // Markup and data protection
  {
    name: "DisableSaveToDisk",
    category: "AnnotationsGovernance",
    title: ["Impedir salvar em disco", "Impedir guardar en disco", "Block saving to disk"],
    about: [
      "Para ambientes com dados sigilosos. As capturas só vão para a área de transferência: sem salvar, sem abrir a pasta e sem arrastar para outros programas.",
      "Para entornos con datos confidenciales. Las capturas solo van al portapapeles: sin guardar, sin abrir la carpeta y sin arrastrar a otros programas.",
      "For places with confidential data. The captures only go to the clipboard: no saving, no opening of the folder and no dragging to other programs.",
    ],
    on: [
      "O Atlas não salva nem exporta arquivos. A pessoa ainda pode colar a imagem em outro programa e salvar por ele. As capturas recentes não passam de uma versão para a outra.",
      "Atlas no guarda ni exporta archivos. La persona todavía puede pegar la imagen en otro programa y guardarla allí. Las capturas recientes no pasan de una versión a otra.",
      "Atlas neither saves nor exports files. People can still paste the picture in another program and save it there. The recent captures do not go from one version to the next.",
    ],
    off: ["A pessoa pode salvar.", "La persona puede guardar.", "People can save."],
    unset: ["O mesmo que Desabilitado.", "Lo mismo que Deshabilitada.", "The same as Disabled."],
  },
  {
    name: "EnforceWatermark",
    category: "AnnotationsGovernance",
    suggest: true,
    title: ["Marca d'água em toda captura", "Marca de agua en cada captura", "Watermark on every capture"],
    about: [
      "Carimba um texto no canto da imagem. Enquanto a política “Texto da marca d'água” não definir o texto, cada pessoa pode mudá-lo.",
      "Estampa un texto en la esquina de la imagen. Mientras la directiva “Texto de la marca de agua” no defina el texto, cada persona puede cambiarlo.",
      "Stamps a text in the corner of the picture. As long as the policy “Text of the watermark” does not set the text, each person can change it.",
    ],
    on: [
      "Toda captura leva o carimbo, e ninguém o tira no editor. Só não há espaço para ele em uma imagem com menos de 90 pontos de largura e menos de 50 de altura.",
      "Cada captura lleva el texto, y nadie lo quita en el editor. Solo no hay espacio para él en una imagen de menos de 90 puntos de ancho y menos de 50 de alto.",
      "Every capture has the stamp, and nobody removes it in the editor. Only a picture with less than 90 points of width and less than 50 of height has no room for it.",
    ],
    off: ["Nenhuma captura leva o carimbo.", "Ninguna captura lleva el texto.", "No capture has the stamp."],
    unset: ["Cada pessoa decide. Vem desligado.", "Cada persona decide. Viene desactivado.", "Each person decides. It comes turned off."],
  },
  {
    name: "WatermarkTemplate",
    category: "AnnotationsGovernance",
    suggest: true,
    title: ["Texto da marca d'água", "Texto de la marca de agua", "Text of the watermark"],
    about: [
      "O Atlas troca {company}, {user}, {machine}, {date} e {time} pelos valores do momento. Só aparece com a marca d'água ligada.",
      "Atlas reemplaza {company}, {user}, {machine}, {date} y {time} por los valores del momento. Solo aparece con la marca de agua activada.",
      "Atlas replaces {company}, {user}, {machine}, {date} and {time} with the values of the moment. It only shows with the watermark turned on.",
    ],
    unset: ["Cada pessoa decide. Vem com usuário, computador, data e hora.", "Cada persona decide. Viene con usuario, equipo, fecha y hora.", "Each person decides. It comes with the user, the computer, the date and the time."],
    fields: [
      text("WatermarkTemplate", ["Texto:", "Texto:", "Text:"], 160, { start: "{user} · {machine} · {date} {time}", example: "{company} · {user} · {date} {time}" }),
    ],
  },
  {
    name: "DisableOcr",
    category: "AnnotationsGovernance",
    title: ["Desativar a leitura de texto (OCR)", "Desactivar la lectura de texto (OCR)", "Turn off text reading (OCR)"],
    about: [
      "Tira os botões e o atalho que copiam o texto de uma imagem. A leitura é feita no próprio computador e nunca envia nada.",
      "Quita los botones y el atajo que copian el texto de una imagen. La lectura se hace en el propio equipo y nunca envía nada.",
      "Removes the buttons and the shortcut that copy the text of a picture. The reading is done on the computer itself and never sends anything.",
    ],
    on: ["Ninguém copia texto da tela com o Atlas.", "Nadie copia texto de la pantalla con Atlas.", "Nobody copies text from the screen with Atlas."],
    off: ["A leitura de texto funciona.", "La lectura de texto funciona.", "Text reading works."],
    unset: ["O mesmo que Desabilitado.", "Lo mismo que Deshabilitada.", "The same as Disabled."],
  },
  {
    name: "DisableQrScanner",
    category: "AnnotationsGovernance",
    title: ["Desativar a leitura de códigos", "Desactivar la lectura de códigos", "Turn off code reading"],
    about: [
      "Tira os botões que leem códigos QR e de barras. Não depende da política da leitura de texto.",
      "Quita los botones que leen códigos QR y de barras. No depende de la directiva de la lectura de texto.",
      "Removes the buttons that read QR codes and barcodes. It does not depend on the policy of text reading.",
    ],
    on: ["Ninguém lê códigos com o Atlas.", "Nadie lee códigos con Atlas.", "Nobody reads codes with Atlas."],
    off: ["A leitura de códigos funciona.", "La lectura de códigos funciona.", "Code reading works."],
    unset: ["O mesmo que Desabilitado.", "Lo mismo que Deshabilitada.", "The same as Disabled."],
  },
  {
    name: "DisablePinToScreen",
    category: "AnnotationsGovernance",
    title: ["Desativar fixar na tela", "Desactivar fijar en la pantalla", "Turn off pinning to the screen"],
    about: [
      "Tira a opção de deixar uma captura flutuando sobre as outras janelas.",
      "Quita la opción de dejar una captura flotando sobre las demás ventanas.",
      "Removes the option of leaving a capture floating over the other windows.",
    ],
    on: ["Ninguém fixa capturas.", "Nadie fija capturas.", "Nobody pins captures."],
    off: ["Fixar na tela funciona.", "Fijar en la pantalla funciona.", "Pinning works."],
    unset: ["O mesmo que Desabilitado.", "Lo mismo que Deshabilitada.", "The same as Disabled."],
  },
  {
    name: "MaxHistoryItems",
    category: "AnnotationsGovernance",
    title: ["Quantidade de capturas recentes", "Cantidad de capturas recientes", "Number of recent captures"],
    about: [
      "Capturas guardadas na página Recentes, de 0 a 100. Ficam só na memória e somem quando o Atlas fecha. Com 0, nada é guardado.",
      "Capturas guardadas en la página Recientes, de 0 a 100. Quedan solo en la memoria y desaparecen al cerrar Atlas. Con 0, no se guarda nada.",
      "Captures kept in the Recent page, from 0 to 100. They live in memory only and are gone when Atlas closes. With 0, nothing is kept.",
    ],
    unset: ["São guardadas 24.", "Se guardan 24.", "24 are kept."],
    fields: [number("MaxHistoryItems", ["Capturas (0 a 100):", "Capturas (0 a 100):", "Captures (0 to 100):"], 0, 100, 24, { example: 10 })],
  },
  {
    name: "DefaultStepStartNumber",
    category: "AnnotationsGovernance",
    suggest: true,
    title: ["Primeiro número dos passos", "Primer número de los pasos", "First step number"],
    about: [
      "Número em que a ferramenta de passos numerados começa, de 1 a 999.",
      "Número en que empieza la herramienta de pasos numerados, de 1 a 999.",
      "Number where the numbered steps tool begins, from 1 to 999.",
    ],
    unset: ["Cada pessoa decide. Vem com 1.", "Cada persona decide. Viene con 1.", "Each person decides. It comes with 1."],
    fields: [number("DefaultStepStartNumber", ["Primeiro número (1 a 999):", "Primer número (1 a 999):", "First number (1 to 999):"], 1, 999, 1, { example: 10 })],
  },
  {
    name: "DefaultAnnotationStyle",
    category: "AnnotationsGovernance",
    suggest: true,
    title: ["Estilo das anotações", "Estilo de las anotaciones", "Style of the markup"],
    about: [
      "Cor e espessura com que as setas, as formas e os números começam, e se cada captura no editor já vem com a moldura.",
      "Color y grosor con que empiezan las flechas, las formas y los números, y si cada captura en el editor ya viene con el marco.",
      "Color and thickness that arrows, shapes and numbers begin with, and whether each capture in the editor comes with the frame.",
    ],
    unset: ["Cada pessoa decide. Vem em vermelho, com espessura 3 e sem moldura.", "Cada persona decide. Viene en rojo, con grosor 3 y sin marco.", "Each person decides. It comes in red, with thickness 3 and without the frame."],
    fields: [
      text("DefaultStrokeColor", ["Cor (#RRGGBB):", "Color (#RRGGBB):", "Color (#RRGGBB):"], 16, { start: "#EF4444" }),
      number("DefaultStrokeThickness", ["Espessura (1 a 12):", "Grosor (1 a 12):", "Thickness (1 to 12):"], 1, 12, 3, { example: 5 }),
      check("BeautyFrameByDefault", ["Usar a moldura em cada captura no editor", "Usar el marco en cada captura en el editor", "Use the frame in each capture in the editor"]),
    ],
  },
  {
    name: "PrivacyRedactionDefaults",
    category: "AnnotationsGovernance",
    suggest: true,
    title: ["Intensidade de desfocar, pixelar e destacar", "Intensidad de desenfocar, pixelar y destacar", "Strength of blur, pixelate and spotlight"],
    about: [
      "Força com que os efeitos começam. Desfocar e pixelar podem ser revertidos: para dados sigilosos, oriente as pessoas a usar a tarja (tecla K), que remove os pixels.",
      "Fuerza con que empiezan los efectos. Desenfocar y pixelar se pueden revertir: para datos confidenciales, indique a las personas que usen la franja (tecla K), que elimina los píxeles.",
      "Strength that the effects begin with. Blur and pixelate can be reversed: for confidential data, tell people to use the redaction bar (K key), which removes the pixels.",
    ],
    unset: ["Cada pessoa decide. Vem com 14 e 55%.", "Cada persona decide. Viene con 14 y 55%.", "Each person decides. It comes with 14 and 55%."],
    fields: [
      number("BlurStrength", ["Desfocar e pixelar (4 a 28):", "Desenfocar y pixelar (4 a 28):", "Blur and pixelate (4 to 28):"], 4, 28, 14, { example: 20 }),
      number("DimOpacityPercent", ["Escurecimento em volta do destaque (20 a 85%):", "Oscurecimiento alrededor del foco (20 a 85%):", "Darkness around the spotlight (20 to 85%):"], 20, 85, 55, { example: 70 }),
    ],
  },

  // Updates
  {
    name: "EnableAutoUpdate",
    category: "UpdatesMaintenance",
    title: ["Permitir atualizações pelo Atlas", "Permitir actualizaciones por Atlas", "Allow updates by Atlas"],
    about: [
      "Chave geral. Desabilite quando cada versão for enviada pelo Intune ou por outra ferramenta.",
      "Interruptor general. Deshabilítela cuando cada versión se envíe por Intune o por otra herramienta.",
      "Main switch. Disable it when each version is sent by Intune or by another tool.",
    ],
    on: ["O Atlas procura versões novas, do jeito definido em “Quando houver uma versão nova”.", "Atlas busca versiones nuevas, como se defina en “Cuando haya una versión nueva”.", "Atlas looks for new versions, the way defined in “When there is a new version”."],
    off: ["O Atlas nunca procura nem instala versões.", "Atlas nunca busca ni instala versiones.", "Atlas never looks for or installs versions."],
    unset: ["O mesmo que Habilitado.", "Lo mismo que Habilitada.", "The same as Enabled."],
  },
  {
    name: "AutoUpdateMode",
    category: "UpdatesMaintenance",
    suggest: true,
    title: ["Quando houver uma versão nova", "Cuando haya una versión nueva", "When there is a new version"],
    about: [
      "O que o Atlas faz ao encontrar uma versão nova. Nas instalações por MSI a troca é feita pelo sistema, sem janelas e sem pedir administrador, quando ninguém está capturando.",
      "Lo que hace Atlas al encontrar una versión nueva. En las instalaciones por MSI el cambio lo hace el sistema, sin ventanas y sin pedir administrador, cuando nadie está capturando.",
      "What Atlas does when it finds a new version. In MSI installations the system makes the change, without windows and without asking for an administrator, when nobody is capturing.",
    ],
    unset: ["Instala em silêncio, e cada pessoa pode mudar.", "Instala en silencio, y cada persona puede cambiarlo.", "It installs silently, and each person can change that."],
    fields: [
      list("AutoUpdateMode", ["Ação:", "Acción:", "Action:"], [
        ["AutoInstall", "UpdMode_AutoInstall", ["Instalar em silêncio", "Instalar en silencio", "Install silently"]],
        ["NotifyOnly", "UpdMode_NotifyOnly", ["Só avisar a pessoa", "Solo avisar a la persona", "Only tell the person"]],
        ["ManualOnly", "UpdMode_ManualOnly", ["Só quando a pessoa verificar", "Solo cuando la persona verifique", "Only when the person checks"]],
        ["Disabled", "UpdMode_Disabled", ["Nunca procurar", "Nunca buscar", "Never look"]],
      ], { example: "NotifyOnly" }),
    ],
  },
  {
    name: "UpdateCheckIntervalHours",
    category: "UpdatesMaintenance",
    suggest: true,
    title: ["Horas entre as verificações", "Horas entre las verificaciones", "Hours between checks"],
    about: ["De 1 a 720 horas (30 dias).", "De 1 a 720 horas (30 días).", "From 1 to 720 hours (30 days)."],
    unset: ["Uma vez por dia, e cada pessoa pode mudar.", "Una vez al día, y cada persona puede cambiarlo.", "Once a day, and each person can change that."],
    fields: [number("UpdateCheckIntervalHours", ["Horas (1 a 720):", "Horas (1 a 720):", "Hours (1 to 720):"], 1, 720, 24, { example: 12 })],
  },
  {
    name: "CustomUpdateUrl",
    category: "UpdatesMaintenance",
    title: ["Outro endereço de atualização", "Otra dirección de actualización", "Another update address"],
    about: [
      "Para quem guarda as versões em um servidor da empresa: um endereço https:// ou dono/repositório no GitHub. O servidor precisa seguir o formato descrito na documentação.",
      "Para quien guarda las versiones en un servidor de la empresa: una dirección https:// o dueño/repositorio en GitHub. El servidor debe seguir el formato descrito en la documentación.",
      "For whoever keeps the versions in a server of the company: an https:// address or owner/repository on GitHub. The server has to follow the format described in the documentation.",
    ],
    unset: ["O Atlas usa a página oficial no GitHub.", "Atlas usa la página oficial en GitHub.", "Atlas uses the official page on GitHub."],
    fields: [
      text("CustomUpdateUrl", ["Endereço:", "Dirección:", "Address:"], 260, { start: "sesantanajr/Atlas-ScreenShot", example: "https://atualizacoes.contoso.com/atlas" }),
    ],
  },

  // Keep Atlas always running
  {
    name: "ProtectionProfile",
    category: "SecurityPersistence",
    title: ["Perfil de proteção", "Perfil de protección", "Protection profile"],
    about: [
      "Liga de uma vez as proteções abaixo. Use Máximo para que o Atlas esteja sempre aberto. Uma política individual desta pasta vale mais do que o perfil.",
      "Activa de una vez las protecciones de abajo. Use Máximo para que Atlas esté siempre abierto. Una directiva individual de esta carpeta vale más que el perfil.",
      "Turns on the protections below all at once. Use Maximum to have Atlas always open. A single policy of this folder is worth more than the profile.",
    ],
    more: [
      "O perfil Nenhum não desfaz a proteção que veio do instalador ou que a pessoa ligou. Para desfazer, desabilite “Tirar a opção de sair”.",
      "El perfil Ninguno no deshace la protección que vino del instalador o que la persona activó. Para deshacerla, deshabilite “Quitar la opción de salir”.",
      "The profile None does not undo the protection that came from the setup or that the person turned on. To undo it, disable “Remove the way to exit”.",
    ],
    unset: ["O mesmo que Nenhum.", "Lo mismo que Ninguno.", "The same as None."],
    fields: [
      list("ProtectionProfile", ["Perfil:", "Perfil:", "Profile:"], [
        [0, "ProtProf_Standard", ["0 - Nenhum: a pessoa pode sair", "0 - Ninguno: la persona puede salir", "0 - None: people can exit"]],
        [1, "ProtProf_ManagedTray", ["1 - Bandeja: sem opção de sair, abre com o Windows, ícone sempre visível", "1 - Bandeja: sin opción de salir, se abre con Windows, icono siempre visible", "1 - Tray: no way to exit, starts with Windows, icon always visible"]],
        [2, "ProtProf_MaxResilience", ["2 - Máximo: o mesmo, e o Atlas volta sozinho e não pode ser finalizado sem administrador", "2 - Máximo: lo mismo, y Atlas vuelve solo y no se puede finalizar sin administrador", "2 - Maximum: the same, and Atlas comes back by itself and cannot be ended without an administrator"]],
      ], { first: 2, example: 2 }),
    ],
  },
  {
    name: "PreventUserExit",
    category: "SecurityPersistence",
    title: ["Tirar a opção de sair", "Quitar la opción de salir", "Remove the way to exit"],
    about: [
      "Tira Sair do menu da bandeja, recusa --quit e --uninstall de quem não é administrador, abre o Atlas com o Windows e mantém o ícone visível. Sozinha, liga também as duas proteções seguintes, a não ser que o perfil seja 1.",
      "Quita Salir del menú de la bandeja, rechaza --quit y --uninstall de quien no es administrador, abre Atlas con Windows y mantiene visible el icono. Por sí sola activa también las dos protecciones siguientes, salvo que el perfil sea 1.",
      "Removes Exit from the tray menu, refuses --quit and --uninstall from people who are not administrators, starts Atlas with Windows and keeps the icon visible. By itself it also turns on the next two protections, unless the profile is 1.",
    ],
    on: ["A pessoa não consegue sair do Atlas.", "La persona no puede salir de Atlas.", "People cannot exit Atlas."],
    off: ["A pessoa pode sair, mesmo com um perfil de proteção.", "La persona puede salir, incluso con un perfil de protección.", "People can exit, even with a protection profile."],
    unset: ["Vale o perfil de proteção. Sem perfil, a pessoa decide.", "Se aplica el perfil de protección. Sin perfil, la persona decide.", "The protection profile decides. Without one, the person does."],
  },
  {
    name: "EnableWatchdogGuardian",
    category: "SecurityPersistence",
    title: ["Reabrir se for encerrado", "Reabrir si se cierra", "Reopen when it is ended"],
    about: [
      "Um segundo processo do próprio Atlas espera e o abre de novo em cerca de um segundo. Se os dois forem encerrados, uma tarefa agendada do Windows abre o Atlas em até um minuto.",
      "Un segundo proceso del propio Atlas espera y lo abre de nuevo en cerca de un segundo. Si se cierran los dos, una tarea programada de Windows abre Atlas en un minuto como máximo.",
      "A second process of Atlas itself waits and opens it again in about one second. When both are ended, a scheduled task of Windows opens Atlas within one minute.",
    ],
    on: ["O Atlas volta sozinho.", "Atlas vuelve solo.", "Atlas comes back by itself."],
    off: ["O Atlas fica fechado até alguém abrir.", "Atlas queda cerrado hasta que alguien lo abra.", "Atlas stays closed until somebody opens it."],
    unset: ["Vale o perfil de proteção. Sem perfil, a pessoa decide.", "Se aplica el perfil de protección. Sin perfil, la persona decide.", "The protection profile decides. Without one, the person does."],
  },
  {
    name: "ProtectProcessDacl",
    category: "SecurityPersistence",
    title: ["Impedir finalizar a tarefa", "Impedir finalizar la tarea", "Block ending the task"],
    about: [
      "Quem não é administrador recebe “Acesso negado” ao finalizar o Atlas no Gerenciador de Tarefas. O sistema e os administradores continuam podendo.",
      "Quien no es administrador recibe “Acceso denegado” al finalizar Atlas en el Administrador de tareas. El sistema y los administradores siguen pudiendo.",
      "People who are not administrators get “Access is denied” when they end Atlas in the Task Manager. The system and the administrators still can.",
    ],
    on: ["Só um administrador finaliza a tarefa.", "Solo un administrador finaliza la tarea.", "Only an administrator ends the task."],
    off: ["Qualquer pessoa finaliza a tarefa.", "Cualquier persona finaliza la tarea.", "Anybody ends the task."],
    unset: ["Vale o perfil de proteção. Sem perfil, a pessoa decide.", "Se aplica el perfil de protección. Sin perfil, la persona decide.", "The protection profile decides. Without one, the person does."],
  },
  {
    name: "AlwaysShowTrayIcon",
    category: "SecurityPersistence",
    suggest: true,
    title: ["Ícone sempre visível na bandeja", "Icono siempre visible en la bandeja", "Icon always visible in the tray"],
    about: [
      "Mantém o ícone ao lado do relógio, fora do menu de ícones ocultos do Windows 11.",
      "Mantiene el icono al lado del reloj, fuera del menú de iconos ocultos de Windows 11.",
      "Keeps the icon beside the clock, out of the hidden icons menu of Windows 11.",
    ],
    on: ["O ícone volta para a barra se alguém o esconder.", "El icono vuelve a la barra si alguien lo oculta.", "The icon goes back to the taskbar when somebody hides it."],
    off: ["O Windows e a pessoa decidem.", "Windows y la persona deciden.", "Windows and the person decide."],
    unset: ["Cada pessoa decide. Vem ligado.", "Cada persona decide. Viene activado.", "Each person decides. It comes turned on."],
  },

  // Branding and interface
  {
    name: "CompanyBranding",
    category: "EnterpriseBranding",
    title: ["Nome e logotipo da empresa", "Nombre y logotipo de la empresa", "Name and logo of the company"],
    about: [
      "Aparecem no alto da janela e na bandeja. O nome também vale para {company} nos arquivos e na marca d'água. O logotipo é um PNG, JPEG ou ICO de até 5 MB em um disco local: endereços de rede são ignorados. Guarde-o em uma pasta que só administradores alterem.",
      "Aparecen en la parte superior de la ventana y en la bandeja. El nombre también se usa para {company} en los archivos y en la marca de agua. El logotipo es un PNG, JPEG o ICO de hasta 5 MB en un disco local: las direcciones de red se ignoran. Guárdelo en una carpeta que solo cambien los administradores.",
      "They show at the top of the window and in the tray. The name is also used for {company} in the files and in the watermark. The logo is a PNG, JPEG or ICO of up to 5 MB in a local disk: network addresses are ignored. Keep it in a folder that only administrators can change.",
    ],
    unset: ["Aparece o nome do Atlas.", "Aparece el nombre de Atlas.", "The name of Atlas shows."],
    fields: [
      text("CompanyName", ["Nome da empresa:", "Nombre de la empresa:", "Name of the company:"], 64, { example: "Contoso" }),
      text("CustomAppSubtitle", ["Linha abaixo do nome (opcional):", "Línea debajo del nombre (opcional):", "Line below the name (optional):"], 96, { example: "TI Contoso" }),
      text("CustomLogoPath", ["Arquivo do logotipo (opcional, por exemplo %ProgramData%\\Contoso\\logo.png):", "Archivo del logotipo (opcional, por ejemplo %ProgramData%\\Contoso\\logo.png):", "File of the logo (optional, for example %ProgramData%\\Contoso\\logo.png):"], 260, { example: "%ProgramData%\\Contoso\\logo.png" }),
    ],
  },
  {
    name: "CompanySupportLink",
    category: "EnterpriseBranding",
    title: ["Botão de suporte", "Botón de soporte", "Support button"],
    about: [
      "Botão no menu da janela e na bandeja que abre o portal de chamados ou um e-mail. Aceita https:, http: e mailto:.",
      "Botón en el menú de la ventana y en la bandeja que abre el portal de incidencias o un correo. Acepta https:, http: y mailto:.",
      "Button in the menu of the window and in the tray that opens the help desk or an e-mail. It accepts https:, http: and mailto:.",
    ],
    unset: ["Não há botão de suporte.", "No hay botón de soporte.", "There is no support button."],
    fields: [
      text("CustomSupportLabel", ["Texto do botão:", "Texto del botón:", "Text of the button:"], 48, { start: ["Suporte de TI", "Soporte de TI", "IT support"] }),
      text("CustomSupportUrl", ["Endereço (por exemplo https://suporte.contoso.com):", "Dirección (por ejemplo https://soporte.contoso.com):", "Address (for example https://support.contoso.com):"], 260, { example: "https://suporte.contoso.com" }),
    ],
  },
  {
    name: "TrayClickAction",
    category: "EnterpriseBranding",
    suggest: true,
    title: ["Clique no ícone da bandeja", "Clic en el icono de la bandeja", "Click on the tray icon"],
    about: ["O que um clique no ícone faz. O botão direito sempre abre o menu.", "Lo que hace un clic en el icono. El botón derecho siempre abre el menú.", "What a click on the icon does. The right button always opens the menu."],
    unset: ["Cada pessoa decide. Vem fazendo uma captura.", "Cada persona decide. Viene haciendo una captura.", "Each person decides. It comes taking a capture."],
    fields: [
      list("TrayClickAction", ["Ação:", "Acción:", "Action:"], [
        ["StartCapture", "TrayAct_StartCapture", ["Fazer uma captura", "Hacer una captura", "Take a capture"]],
        ["OpenHub", "TrayAct_OpenHub", ["Abrir a janela do Atlas", "Abrir la ventana de Atlas", "Open the window of Atlas"]],
        ["QuickOcr", "TrayAct_QuickOcr", ["Copiar texto da tela", "Copiar texto de la pantalla", "Copy text from the screen"]],
        ["RepeatLastRegion", "TrayAct_RepeatLastRegion", ["Repetir a última área", "Repetir la última área", "Repeat the last area"]],
      ], { example: "OpenHub" }),
    ],
  },
  {
    name: "HideUpdateSettings",
    category: "EnterpriseBranding",
    title: ["Esconder a página Atualizações", "Ocultar la página Actualizaciones", "Hide the Updates page"],
    about: [
      "Tira a página e os avisos de atualização da janela. Não desliga as atualizações: isso é com as políticas de Atualizações.",
      "Quita la página y los avisos de actualización de la ventana. No desactiva las actualizaciones: eso lo hacen las directivas de Actualizaciones.",
      "Removes the page and the update messages from the window. It does not turn the updates off: the policies of Updates do that.",
    ],
    on: ["A página não aparece.", "La página no aparece.", "The page does not show."],
    off: ["A página aparece.", "La página aparece.", "The page shows."],
    unset: ["O mesmo que Desabilitado.", "Lo mismo que Deshabilitada.", "The same as Disabled."],
  },
  {
    name: "HideAboutSection",
    category: "EnterpriseBranding",
    title: ["Esconder a página Sobre", "Ocultar la página Acerca de", "Hide the About page"],
    about: ["Tira a página Sobre do menu da janela.", "Quita la página Acerca de del menú de la ventana.", "Removes the About page from the menu of the window."],
    on: ["A página não aparece.", "La página no aparece.", "The page does not show."],
    off: ["A página aparece.", "La página aparece.", "The page shows."],
    unset: ["O mesmo que Desabilitado.", "Lo mismo que Deshabilitada.", "The same as Disabled."],
  },
];
