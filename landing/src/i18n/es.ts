import type { Dict } from "./en";

export const es: Dict = {
  langLabel: "Idioma",

  motion: {
    label: "Animaciones",
    hint: "Desactiva las animaciones para una página más ligera y rápida",
  },

  meta: {
    title: "Hydrodrag — Mira de dónde viene tu resistencia al nadar",
    description:
      "App 3D gratuita para nadadores y entrenadores: coloca un cuerpo en el agua y mira qué te frena al nadar. Para Windows, Linux y macOS, funciona sin conexión.",
  },

  nav: {
    home: "Inicio de Hydrodrag",
    app: "La app",
    explore: "Compara posturas",
    video: "Demo",
    model: "El modelo",
    contact: "Contacto",
    github: "GitHub",
  },

  hero: {
    eyebrow: "Gratis · código en GitHub · para nadadores y entrenadores",
    titleHtml: "Mira de dónde viene tu <em>resistencia</em>.",
    lede: "Coloca un cuerpo 3D en el agua, ajusta la velocidad y la profundidad, y un mapa de calor en vivo te muestra qué partes de ti te frenan más. Mueve una articulación y los números cambian al instante.",
    downloadAny: "Consigue la app de escritorio",
    source: "Ver el código",
    hint: "toca el agua",
  },

  app: {
    eyebrow: "La app",
    title: "Hecha para nadadores, no para ingenieros.",
    lede: "Sin configuración, sin mallas, sin esperar una simulación. Todo lo que ves abajo se actualiza mientras mueves un control.",
  },

  lanes: {
    eyebrow: "Y en los siguientes carriles",
    title: "Pequeños cambios, medidos.",
    lane: "Carril",
    items: [
      {
        title: "La profundidad lo cambia todo",
        text: "Deslízate en la superficie o a 0,6 m y mira cómo sube y baja la resistencia por oleaje. Por eso la fase subacuática después de cada pared es la parte más rápida de la carrera.",
        statNote: "el mismo streamline a 0,15 m en vez de 0,6 m",
      },
      {
        title: "Fija una referencia",
        text: "Fija tu mejor streamline. Cada cambio posterior muestra la diferencia en newtons y en porcentaje, en total y por parte del cuerpo.",
        statNote: "levantar la cabeza 35° para mirar al frente",
      },
      {
        title: "Tu cuerpo, tus números",
        text: "Ajusta estatura, masa y las proporciones de brazos, piernas, torso y hombros. Mira el área frontal, el área de arrastre (CdA) y la potencia necesaria para mantener un ritmo.",
        statNote: "",
      },
      {
        title: "Guárdalo y compártelo",
        text: "Los escenarios se guardan como pequeños archivos JSON. Copia uno al portapapeles y envíalo a tu entrenador o compañero para que lo abra en su equipo.",
        statNote: "",
      },
    ],
  },

  how: {
    eyebrow: "Cómo funciona",
    title: "Un largo, cuatro pasos.",
    lede: "De «creo que mi streamline está bien» a «mi cabeza me cuesta 15 N».",
    steps: [
      { title: "Impúlsate", text: "Elige una postura: streamline cerrado, cabeza arriba, brazos a los lados, rodillas flexionadas, deslizamiento con un brazo." },
      { title: "Ajusta el nado", text: "Velocidad, profundidad, cabeceo y balanceo. El ritmo por 100 m se actualiza sobre la marcha." },
      { title: "Mueve el cuerpo", text: "Mueve los controles de las articulaciones y mira cómo reaccionan al instante el mapa de calor y los totales." },
      { title: "Toca la pared", text: "Fija una referencia, compara, guarda el escenario y compártelo." },
    ],
  },

  explore: {
    eyebrow: "Compara posturas",
    title: "Lo que cuesta levantar la cabeza 35°.",
    lede: "Los mismos números que calcula la app. Mueve la velocidad y mira cómo la resistencia crece más o menos con su cuadrado.",
  },

  video: {
    eyebrow: "Mírala en marcha",
    title: "Menos de un minuto en la app.",
    lede: "Posturas congeladas vistas desde todos los lados, con la resistencia de cada parte del cuerpo. Al mover el control de profundidad aparece la resistencia de ola cuando el nadador llega a la superficie. Al final, un vistazo rápido a las brazadas animadas.",
    alt: "Grabación de pantalla de Hydrodrag: un nadador 3D en posición de streamline, con la cabeza levantada, en T y deslizando con un brazo, visto desde varios ángulos y coloreado según la resistencia, seguido de clips cortos de crol y mariposa.",
    caption: "Grabado en Hydrodrag v0.2.0 en Windows. Sin sonido.",
  },

  model: {
    eyebrow: "El modelo",
    title: "Lo bastante rápido para seguir tus manos.",
    lede: "Hydrodrag usa un modelo de ingeniería en tiempo real, elegido para que los números se actualicen mientras mueves un control.",
    formTerm: "Resistencia de forma",
    formText:
      "La presión de impacto sobre las superficies que dan de frente al flujo, más la succión en la estela detrás de ellas. Un búfer de profundidad a lo largo del flujo decide qué superficies quedan protegidas por las que van delante.",
    frictionTerm: "Fricción de la piel",
    frictionText: "La línea de fricción ITTC-57, con un factor de forma para un cuerpo hidrodinámico.",
    waveTerm: "Resistencia por oleaje",
    waveText: "Alcanza su máximo cerca de la superficie, alrededor de la velocidad de casco, y se desvanece por debajo de unos 0,6 m.",
    calibrationTerm: "Calibración",
    calibrationText: (newtons: string) =>
      `Un streamline cerrado a 2 m/s da ${newtons} N, dentro del rango publicado de 50–80 N de resistencia pasiva en nadadores de élite.`,
    limitsHtml:
      "<b>Límites honestos.</b> Esto no es CFD. Los valores absolutos son estimaciones; el modelo está hecho para comparar una postura con otra. Los ciclos de brazada animados, propulsión incluida, también son estimaciones cuasiestacionarias.",
    tech: "Escrito en Rust con el motor Bevy. Un solo programa, unos 60 fps con gráficos integrados.",
  },

  faq: {
    eyebrow: "Preguntas",
    title: "Respuestas rápidas.",
    items: (n: { tight: string; headUp: string; surface: string }) => [
      {
        q: "¿Qué es Hydrodrag?",
        a: "Hydrodrag es una app de escritorio gratuita que muestra de dónde viene la resistencia de un nadador. Colocas un cuerpo 3D en el agua, ajustas la velocidad y la profundidad, y un mapa de calor en vivo y una lista de partes del cuerpo muestran qué genera más resistencia, en newtons y en porcentaje. Está hecha para nadadores, entrenadores y cualquiera con curiosidad por la técnica de nado.",
      },
      {
        q: "¿Hydrodrag es gratis?",
        a: "Sí. Es gratis para cualquier uso no comercial, incluidos el entrenamiento personal, los clubes, los colegios y la investigación, sin cuenta, anuncios ni suscripción. El uso comercial, como el entrenamiento de pago o un producto de pago, necesita permiso previo.",
      },
      {
        q: "¿En qué ordenadores funciona?",
        a: "En Windows 10 y 11 (64 bits), Linux de 64 bits y macOS 11 o posterior, tanto en Mac con Apple silicon como con Intel. No hay versión para móvil, tableta ni navegador. La interfaz de la app está en inglés.",
      },
      {
        q: "¿Funciona sin conexión? ¿Recopila datos?",
        a: "Funciona sin conexión una vez descargada. No hay telemetría, y tus posturas y brazadas se guardan como archivos en tu propio equipo.",
      },
      {
        q: "¿Qué es lo que más frena a un nadador?",
        a: `Se suman tres cosas: la resistencia de forma (la presión del agua sobre las superficies que dan de frente al flujo), la resistencia por oleaje cerca de la superficie y la fricción de la piel. La postura las cambia mucho. En el modelo de Hydrodrag, a 2 m/s, levantar la cabeza 35° en streamline aumenta la resistencia total un ${n.headUp}, y deslizarse a 0,15 m de profundidad en vez de 0,6 m la aumenta un ${n.surface}.`,
      },
      {
        q: "¿Qué tan precisos son los números?",
        a: `Son estimaciones de un modelo de ingeniería en tiempo real, no CFD ni una medición de laboratorio. Un streamline cerrado a 2 m/s da ${n.tight} N, dentro del rango de 50–80 N publicado para nadadores de élite. Úsala para comparar una postura con otra, más que para obtener totales exactos.`,
      },
      {
        q: "¿Puede mostrar brazadas completas y no solo un deslizamiento?",
        a: "Sí. Anima crol, espalda, braza, mariposa y la patada de delfín subacuática, y muestra la resistencia y la propulsión a lo largo del ciclo. Puedes editar las brazadas, comparar dos y compartirlas como archivos.",
      },
    ],
  },

  download: {
    version: (v: string) => `Versión ${v}`,
    latest: "Última versión",
    count: (n: string) => `${n} descargas`,
    title: "Consigue Hydrodrag.",
    lede: "Gratis para uso personal, de equipo y escolar. Sin permisos de administrador, sin cuenta y funciona sin conexión.",
    forOs: (os: string) => `Descargar para ${os}`,
    systems: {
      windows: "Windows 10/11, 64 bits",
      linux: "Linux, 64 bits (x86-64)",
      macos: "macOS, Apple silicon e Intel",
      all: "Windows · Linux · macOS",
    },
    alt: {
      windows: ".zip portátil",
      linux: "Archivo .tar.gz",
    },
    mobileNote:
      "Hydrodrag es una app de escritorio. Abre esta página en un ordenador con Windows, Linux o macOS para instalarla, o elige un archivo aquí abajo.",
    allTitle: "Todas las descargas",
    formats: {
      installer: "Instalador (.exe)",
      zip: "Portátil (.zip)",
      appImage: "AppImage",
      tarGz: "Archivo (.tar.gz)",
      dmg: "Imagen de disco (.dmg)",
    },
    installTitle: "Cómo instalarla",
    install: {
      windows: {
        title: "Instalar en Windows",
        stepsHtml: [
          "Ejecuta <code>hydrodrag-setup-windows-x64.exe</code>. Se instala solo para tu usuario, así que no pide permisos de administrador.",
          "Si Windows SmartScreen dice que no reconoce la app (aún no tiene firma de código), haz clic en <b>Más información</b> y luego en <b>Ejecutar de todas formas</b>.",
          "Abre Hydrodrag desde el menú Inicio, el acceso directo del escritorio o buscando <b>Hydrodrag</b> en la búsqueda de Windows.",
          "¿Prefieres no instalar nada? Descomprime <code>hydrodrag-windows-x64.zip</code> donde quieras y ejecuta <code>hydrodrag.exe</code>.",
        ],
      },
      linux: {
        title: "Instalar en Linux",
        stepsHtml: [
          "Dale permiso de ejecución al AppImage: ejecuta <code>chmod +x hydrodrag-linux-x86_64.AppImage</code>, o abre las <b>Propiedades</b> del archivo y activa <b>Permitir ejecutar el archivo como un programa</b>.",
          "Haz doble clic en él o lánzalo desde una terminal con <code>./hydrodrag-linux-x86_64.AppImage</code>. No se instala nada: para quitar Hydrodrag, borra el archivo.",
          "¿Prefieres un archivo comprimido normal? Descomprime <code>hydrodrag-linux-x64.tar.gz</code> y ejecuta <code>hydrodrag</code> desde la carpeta.",
        ],
      },
      macos: {
        title: "Instalar en macOS",
        stepsHtml: [
          "Abre <code>hydrodrag-macos-universal.dmg</code> y arrastra <b>Hydrodrag</b> a <b>Aplicaciones</b>. La misma app funciona en Mac con Apple silicon y con Intel.",
          "Apple aún no ha notarizado la app, así que macOS bloquea la primera apertura. Haz clic derecho (o Control + clic) en Hydrodrag dentro de Aplicaciones, elige <b>Abrir</b> y luego <b>Abrir</b> otra vez.",
          "¿No aparece el botón Abrir (macOS 15 o posterior)? Ve a <b>Ajustes del Sistema → Privacidad y seguridad</b>, baja hasta el final y haz clic en <b>Abrir igualmente</b>. A partir de ahí se abre como cualquier otra app.",
        ],
      },
    },
    allReleases: "Todas las versiones →",
  },

  contact: {
    eyebrow: "Contacto",
    title: "¿Preguntas, ideas, una postura que se ve mal?",
    lede: "Escríbeme. Soy nadador, así que los comentarios de otros nadadores y entrenadores son lo más útil que me puedes enviar.",
    email: "Correo",
    at: "arroba",
    licenseEyebrow: "Licencia",
    licenseHtml: (href: string) =>
      `Cualquiera puede descargar Hydrodrag, usarlo, leer el código y compartirlo, siempre que no sea con fines comerciales. ¿Quieres usarlo comercialmente, por ejemplo en un producto, servicio o programa de entrenamiento de pago? Escríbeme primero. Lee <a href="${href}">la licencia en palabras sencillas</a>.`,
  },

  footer: {
    tagline: "Gratis para uso no comercial · hecho por un nadador, en Rust",
    terms: "Términos y condiciones",
    license: "Licencia",
    source: "Código en GitHub",
  },

  appShot: {
    alt: "Hydrodrag: un nadador en streamline cerrado a 0,6 m de profundidad con un mapa de calor de resistencia, controles de articulaciones a la izquierda y el desglose de la resistencia a la derecha.",
    notes: [
      {
        title: "Mueve cada articulación",
        text: "Cuello, columna, hombros, codos, muñecas, caderas, rodillas y tobillos, todo dentro de los límites anatómicos. El modo simétrico refleja izquierda y derecha.",
      },
      { title: "Ajusta el nado", text: "Velocidad con ritmo por 100 m, profundidad de deslizamiento, cabeceo, balanceo y giro." },
      {
        title: "Mapa de calor en vivo",
        text: "Cada zona de la piel se colorea según la resistencia que genera. Las zonas protegidas, como la cabeza metida entre los brazos, se ven frías.",
      },
      { title: "Resistencia total", text: "En newtons, dividida en forma, oleaje y fricción de la piel, con la potencia necesaria para mantener el ritmo." },
      { title: "De dónde viene", text: "Cada parte del cuerpo ordenada según su parte. Pasa el cursor por una y se ilumina en 3D." },
      { title: "Resistencia según velocidad", text: "La curva de la postura actual, desde un deslizamiento suave hasta velocidad de sprint." },
    ],
  },

  explorer: {
    speed: "Velocidad de deslizamiento",
    pace: "ritmo",
    form: "Forma",
    formText: "presión sobre las superficies que dan de frente al flujo",
    wave: "Oleaje",
    waveText: "energía perdida al formar olas cerca de la superficie",
    friction: "Fricción",
    frictionText: "el agua que roza a lo largo de la piel",
    reference: "referencia",
    tooltip: "{drag} N a {speed} m/s, unos {watts} W para mantenerlo",
    foot: (height: string, mass: string) =>
      `Resultados del modelo para un nadador de ${height} m y ${mass} kg, en deslizamiento pasivo. Pasa el cursor por una fila para ver la postura.`,
    tposeHtml: (ratio: string) =>
      ` Una postura en T costaría <b class="hot">${ratio}×</b> lo de un streamline cerrado, así que no aparece en la gráfica.`,
    presets: {
      "Tight streamline": {
        name: "Streamline cerrado",
        description: "Brazos apretados detrás de la cabeza, manos una sobre otra, puntas de los pies estiradas. Profundidad 0,6 m.",
      },
      "Streamline at surface": {
        name: "Streamline en la superficie",
        description: "El mismo streamline, pero en la superficie: aparece la resistencia por oleaje.",
      },
      "Streamline, head up": {
        name: "Streamline, cabeza arriba 35°",
        description: "Mirando al frente en vez de hacia abajo: la cabeza sale de la sombra de los brazos.",
      },
      "Arms at sides": {
        name: "Brazos a los lados",
        description: "Deslizamiento con los brazos junto al cuerpo (posición de la filipina en braza).",
      },
      "Loose streamline": {
        name: "Streamline suelto",
        description: "Brazos separados, codos y muñecas flexionados, pies sin estirar.",
      },
      "Freestyle glide (one arm)": {
        name: "Deslizamiento de crol (un brazo)",
        description: "Brazo delantero extendido, el otro junto al cuerpo, en la superficie.",
      },
      "Streamline, knees bent": {
        name: "Streamline, rodillas flexionadas",
        description: "Streamline con las rodillas bajadas, como al empezar una patada.",
      },
    },
  },

  swimmer: {
    aria: "Un nadador deslizándose en streamline. Las líneas de flujo se separan alrededor del cuerpo; el pecho y la cabeza brillan más.",
    torso: "Torso",
    head: "Cabeza",
  },

  legal: {
    back: "Volver a Hydrodrag",
    updated: "Última actualización",
    date: "20 de diciembre de 2026",
    translationNote:
      "Esta traducción se ofrece para tu comodidad. Si hay alguna diferencia con la versión en inglés, prevalece la versión en inglés.",
  },

  notFound: {
    title: "Página no encontrada · Hydrodrag",
    description: "Esta página no existe en el sitio web de Hydrodrag.",
    heading: "Fuera del carril.",
    text: "No hay ninguna página en esta dirección. Puede que se haya movido o que el enlace tenga un error.",
  },

  terms: {
    title: "Términos y condiciones · Hydrodrag",
    description:
      "Los términos para usar la app de escritorio Hydrodrag y este sitio web, en palabras sencillas: licencia, descargas, tus datos, estimaciones y responsabilidad.",
    eyebrow: "Términos y condiciones",
    heading: "La letra pequeña, en corto.",
    lede: "Estos términos cubren la app de escritorio Hydrodrag y este sitio web. Al descargar o usar cualquiera de los dos, los aceptas. Si no estás de acuerdo, por favor no los uses.",
    sections: [
      {
        title: "Quién hace Hydrodrag",
        html: "<p>Hydrodrag es un proyecto independiente de Luis Varela, un nadador que escribe software. No es el producto de una empresa y no hay ningún servicio de pago detrás.</p>",
      },
      {
        title: "La licencia",
        html: '<p>Tus derechos para usar, copiar, compartir y modificar la app vienen de la <a href="{license}">licencia PolyForm Noncommercial 1.0.0</a>. En resumen: cualquier uso no comercial es gratis. Vender Hydrodrag, incluirlo en un producto o servicio de pago, o usarlo en entrenamiento o consultoría de pago requiere una licencia aparte y por escrito.</p>',
      },
      {
        title: "Estimaciones, no consejos",
        html: "<p>Hydrodrag usa un modelo simplificado en tiempo real. No es dinámica de fluidos computacional ni una medición de laboratorio, y los valores absolutos son estimaciones. El modelo está hecho para comparar una postura con otra.</p><p>Nada en la app ni en este sitio es un consejo médico, de entrenamiento o de seguridad. Habla con un entrenador o un médico cualificado antes de cambiar tu forma de entrenar, y nunca practiques apneas ni deslizamientos largos bajo el agua sin compañía.</p>",
      },
      {
        title: "Buen uso de la app y del sitio",
        html: "<ul><li>No quites ni cambies los avisos de copyright y de licencia.</li><li>No hagas pasar una versión modificada por el Hydrodrag oficial, ni digas que la respaldo si no es así.</li><li>No uses este sitio ni copias de la app para difundir malware o hacer daño a otras personas.</li></ul>",
      },
      {
        title: "Descargas y actualizaciones",
        html: '<p>Las descargas oficiales vienen solo de la <a href="{releases}">página de versiones en GitHub</a>, a la que enlazan los botones de este sitio. Una copia obtenida en otro lugar puede haber sido modificada.</p><p>La app aún no tiene firma de código, así que Windows y macOS pueden mostrar una advertencia antes de ejecutarla. Las actualizaciones no están garantizadas: las funciones pueden cambiar y el proyecto puede detenerse en cualquier momento.</p>',
      },
      {
        title: "Tus datos",
        html: "<p>La app funciona sin conexión. No hay cuenta ni telemetría, y no envía nada por internet. Tus escenarios se guardan como archivos en tu propio equipo, y tú decides quién los recibe.</p><p>Este sitio web no usa cookies ni analítica. Solo recuerda tu elección de idioma en tu propio navegador. Las empresas que alojan el sitio y las descargas (Cloudflare y GitHub) pueden guardar registros técnicos, como direcciones IP, según sus propias políticas de privacidad. Si me escribes, uso tu dirección solo para responderte.</p>",
      },
      {
        title: "Sin garantía",
        html: "<p>En la medida en que lo permita la ley, Hydrodrag y este sitio se ofrecen tal cual, sin garantía de ningún tipo, incluida la de que sean exactos, estén libres de errores o sirvan para un fin concreto.</p>",
      },
      {
        title: "Limitación de responsabilidad",
        html: "<p>En la medida en que lo permita la ley, no soy responsable de ningún daño o pérdida derivados de usar, o de no poder usar, la app, sus resultados o este sitio. Nada en estos términos limita los derechos que la ley de tu país no permite limitar.</p>",
      },
      {
        title: "Cambios en estos términos",
        html: "<p>Puedo actualizar estos términos a medida que el proyecto crezca. La fecha al principio de esta página indica la versión más reciente. Si sigues usando Hydrodrag después de un cambio, se aplican los nuevos términos.</p>",
      },
    ],
    contactTitle: "Contacto",
    contactText: "¿Preguntas sobre estos términos? Escríbeme o abre un issue en GitHub.",
  },

  license: {
    title: "Licencia · Hydrodrag",
    description:
      "Hydrodrag es gratis para uso no comercial bajo la licencia PolyForm Noncommercial 1.0.0. Qué puedes hacer, qué necesita permiso y el texto legal completo.",
    eyebrow: "Licencia",
    heading: "Gratis para uso no comercial.",
    lede: "Hydrodrag se publica bajo la licencia PolyForm Noncommercial 1.0.0. Esto es lo que significa en palabras sencillas, seguido del texto legal completo.",
    canTitle: "Puedes",
    can: [
      "Descargarlo y usarlo gratis: por tu cuenta, con tu equipo o club, en el colegio o para investigación.",
      "Leer y estudiar el código fuente.",
      "Compartir copias con otras personas, siempre que vayan acompañadas de la licencia y del aviso de copyright.",
      "Modificarlo y construir sobre él, con fines no comerciales.",
    ],
    needTitle: "Necesitas permiso para",
    need: [
      "Vender Hydrodrag o una versión modificada.",
      "Incluirlo en un producto o servicio de pago.",
      "Usarlo en entrenamiento, consultoría u otro trabajo comercial de pago.",
    ],
    commercialTitle: "Licencia comercial",
    commercialText: "¿Quieres usar Hydrodrag comercialmente? Escríbeme primero y acordamos una licencia.",
    noticeTitle: "Aviso obligatorio",
    fullTitle: "Texto completo de la licencia",
    fullNote: "El texto oficial está en inglés, y solo la versión en inglés es legalmente vinculante.",
    disclaimer: "Este resumen está aquí para ayudar, pero no es asesoría legal ni sustituye al texto de la licencia que sigue.",
  },
};
