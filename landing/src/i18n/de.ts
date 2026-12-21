import type { Dict } from "./en";

export const de: Dict = {
  langLabel: "Sprache",

  motion: {
    label: "Animationen",
    hint: "Animationen ausschalten für eine leichtere, schnellere Seite",
  },

  meta: {
    title: "Hydrodrag: Sieh, woher dein Wasserwiderstand kommt",
    description:
      "Kostenlose App für Schwimmer unter Windows, Linux und macOS: Bring einen 3D-Körper im Wasser in Position und sieh live, welche Körperteile den meisten Widerstand erzeugen.",
  },

  nav: {
    home: "Hydrodrag Startseite",
    app: "Die App",
    explore: "Haltungen vergleichen",
    strokes: "Schwimmarten",
    model: "Das Modell",
    contact: "Kontakt",
    github: "GitHub",
  },

  hero: {
    eyebrow: "Kostenlos · Quellcode auf GitHub · für Schwimmer und Trainer",
    titleHtml: "Sieh, woher dein <em>Widerstand</em> kommt.",
    lede: "Bring einen 3D-Körper im Wasser in Position, stell Geschwindigkeit und Tiefe ein, und eine Live-Heatmap zeigt, welche Körperteile dich am meisten bremsen. Beweg ein Gelenk, und die Zahlen ändern sich sofort.",
    downloadAny: "Zur Desktop-App",
    source: "Quellcode ansehen",
    hint: "berühr das Wasser",
  },

  app: {
    eyebrow: "Die App",
    title: "Für Schwimmer gemacht, nicht für Ingenieure.",
    lede: "Keine Einrichtung, kein Vernetzen, kein Warten auf eine Simulation. Alles unten aktualisiert sich, während du einen Regler bewegst.",
  },

  lanes: {
    eyebrow: "Und auf den nächsten Bahnen",
    title: "Kleine Änderungen, gemessen.",
    lane: "Bahn",
    items: [
      {
        title: "Die Tiefe ändert alles",
        text: "Gleite an der Oberfläche oder in 0,6 m Tiefe und sieh, wie der Wellenwiderstand steigt und fällt. Deshalb ist die Unterwasserphase nach jeder Wende der schnellste Teil des Rennens.",
        statNote: "gleiche Streckung in 0,15 m statt 0,6 m Tiefe",
      },
      {
        title: "Eine Referenz festhalten",
        text: "Halte deine beste Streckung fest. Jede Änderung danach zeigt den Unterschied in Newton und Prozent, insgesamt und pro Körperteil.",
        statNote: "Kopf um 35° heben, um nach vorne zu schauen",
      },
      {
        title: "Dein Körper, deine Zahlen",
        text: "Stell Größe, Gewicht und die Proportionen von Armen, Beinen, Rumpf und Schultern ein. Sieh die Stirnfläche, die Widerstandsfläche (CdA) und die Leistung, die du für ein Tempo brauchst.",
        statNote: "",
      },
      {
        title: "Speichern und teilen",
        text: "Szenarien werden als kleine JSON-Dateien gespeichert. Kopier eines in die Zwischenablage und schick es deinem Trainer oder Teamkollegen zum Öffnen auf dessen Rechner.",
        statNote: "",
      },
    ],
  },

  how: {
    eyebrow: "So funktioniert es",
    title: "Eine Bahn, vier Schritte.",
    lede: "Von „Ich glaube, meine Streckung passt“ zu „Mein Kopf kostet mich 15 N“.",
    steps: [
      { title: "Abstoßen", text: "Wähl eine Vorlage: enge Streckung, Kopf hoch, Arme seitlich, Knie gebeugt, Gleiten mit einem Arm." },
      { title: "Schwimmen einstellen", text: "Geschwindigkeit, Tiefe, Nick- und Rollwinkel. Die Zeit pro 100 m passt sich laufend an." },
      { title: "Körper bewegen", text: "Zieh an den Gelenkreglern und sieh, wie Heatmap und Gesamtwerte sofort reagieren." },
      { title: "Anschlagen", text: "Referenz festhalten, vergleichen, Szenario speichern und teilen." },
    ],
  },

  explore: {
    eyebrow: "Haltungen vergleichen",
    title: "Was es kostet, den Kopf um 35° zu heben.",
    lede: "Dieselben Zahlen, die die App berechnet. Verschieb die Geschwindigkeit und sieh, wie der Widerstand ungefähr mit ihrem Quadrat wächst.",
  },

  strokes: {
    eyebrow: "Zugzyklen",
    title: "Wo der Widerstand entsteht und wo der Vortrieb.",
    lede: "Die App animiert jetzt ganze Schwimmzüge und berechnet Widerstand und Vortrieb in jedem Moment des Zyklus. Wähl eine Schwimmart und verfolge sie.",
    picker: "Schwimmart",
    figureAria: "Seitenansicht eines Schwimmers ({name}) über einen ganzen Zugzyklus.",
    chartAria:
      "Widerstand und Vortrieb über einen Zyklus ({name}). Mittlerer Widerstand {drag} N, mittlerer Vortrieb {prop} N. Der Widerstand erreicht sein Maximum von {peak} N bei {at} des Zyklus.",
    rate: "{n} Zyklen/min",
    drag: "Widerstand",
    propulsion: "Vortrieb",
    meanDrag: "Mittlerer Widerstand",
    meanPropulsion: "Mittlerer Vortrieb",
    cycleMean: "Mittel über den Zyklus",
    left: "Linker Arm und linkes Bein",
    right: "Rechter Arm und rechtes Bein",
    phase: "Position im Zyklus",
    cycleAxis: "ein ganzer Zyklus",
    play: "Abspielen",
    pause: "Pause",
    speed: "Abspielgeschwindigkeit",
    footHtml:
      "<b>Eine Schätzung, keine Messung.</b> Die Kräfte sind quasistationär: Jeder Moment wird so berechnet, als würde der Körper in dieser Form mit Schwimmgeschwindigkeit durchs Wasser gleiten. So sieht man, wo im Zug Widerstand und Vortrieb entstehen, aber die Summen sind nicht kalibriert, deshalb müssen sich die beiden Mittelwerte nicht ausgleichen.",
    items: {
      Freestyle: {
        name: "Kraul",
        description: "Wasserfassen mit hohem Ellbogen, Sechser-Beinschlag, Atmung nach links in jedem Zyklus.",
      },
      Backstroke: {
        name: "Rücken",
        description: "Rückholphase mit gestrecktem Arm, Zug mit gebeugtem Arm seitlich, Sechser-Beinschlag und kräftige Rollbewegung.",
      },
      Breaststroke: {
        name: "Brust",
        description: "Außenzug, Innenzug mit Atmung, Arme schnellen nach vorn, Peitschenschlag, Gleitphase.",
      },
      Butterfly: {
        name: "Delfin",
        description: "Beide Arme gleichzeitig, Schlüssellochzug, flache, weite Rückholphase, zwei Delfinkicks und eine Atmung pro Zyklus.",
      },
      "Underwater dolphin kick": {
        name: "Unterwasser-Delfinkick",
        description: "Stromlinie in 0,8 m Tiefe mit einer Körperwelle von der Brust bis zu den Zehen, etwa zwei Kicks pro Sekunde.",
      },
    } as Record<string, { name: string; description: string }>,
  },

  video: {
    eyebrow: "In Aktion",
    title: "Knapp eine Minute in der App.",
    lede: "Schwimmzüge in Echtzeit, die Kamera kreist um den Schwimmer, und der Widerstand jedes Körperteils ändert sich mit. Nichts ist beschleunigt.",
    alt: "Bildschirmaufnahme von Hydrodrag: Ein 3D-Schwimmer durchläuft Kraul-, Schmetterlings-, Brust- und Rückenzyklen, der Körper ist nach Widerstand eingefärbt und die Diagramme aktualisieren sich.",
    caption: "Aufgenommen mit Hydrodrag v0.2.0 unter Windows. Ohne Ton.",
  },

  model: {
    eyebrow: "Das Modell",
    title: "Schnell genug, um deinen Händen zu folgen.",
    lede: "Hydrodrag nutzt ein ingenieurtechnisches Echtzeitmodell, damit sich die Zahlen aktualisieren, während du einen Regler bewegst.",
    formTerm: "Formwiderstand",
    formText:
      "Staudruck auf Flächen, die der Strömung zugewandt sind, plus Sog im Nachlauf dahinter. Ein Tiefenpuffer entlang der Strömung entscheidet, welche Flächen von den vorderen abgeschirmt werden.",
    frictionTerm: "Hautreibung",
    frictionText: "Die ITTC-57-Reibungslinie, mit einem Formfaktor für einen stromlinienförmigen Körper.",
    waveTerm: "Wellenwiderstand",
    waveText: "Am größten nahe der Oberfläche um die Rumpfgeschwindigkeit, ab etwa 0,6 m Tiefe verschwindet er.",
    calibrationTerm: "Kalibrierung",
    calibrationText: (newtons: string) =>
      `Eine enge Streckung bei 2 m/s ergibt ${newtons} N, innerhalb der veröffentlichten Spanne von 50–80 N passivem Widerstand bei Spitzenschwimmern.`,
    limitsHtml:
      "<b>Ehrliche Grenzen.</b> Das ist keine CFD. Absolute Zahlen sind Schätzungen; das Modell ist dafür gebaut, eine Haltung mit einer anderen zu vergleichen. Auch die animierten Zugzyklen samt Vortrieb sind quasistationäre Schätzungen.",
    tech: "Geschrieben in Rust mit der Bevy-Engine. Ein Programm, etwa 60 fps auf integrierter Grafik.",
  },

  download: {
    version: (v: string) => `Version ${v}`,
    latest: "Neueste Version",
    title: "Hol dir Hydrodrag.",
    lede: "Kostenlos für private Nutzung, Vereine und Schulen. Keine Administratorrechte, kein Konto, und es läuft offline.",
    forOs: (os: string) => `Für ${os} herunterladen`,
    systems: {
      windows: "Windows 10/11, 64-Bit",
      linux: "Linux, 64-Bit (x86-64)",
      macos: "macOS, Apple Silicon und Intel",
      all: "Windows · Linux · macOS",
    },
    alt: {
      windows: "Portable .zip",
      linux: ".tar.gz-Archiv",
    },
    mobileNote:
      "Hydrodrag ist eine Desktop-App. Öffne diese Seite auf einem Computer mit Windows, Linux oder macOS, um sie zu installieren, oder wähl unten eine Datei.",
    allTitle: "Alle Downloads",
    formats: {
      installer: "Installer (.exe)",
      zip: "Portable (.zip)",
      appImage: "AppImage",
      tarGz: "Archiv (.tar.gz)",
      dmg: "Disk-Image (.dmg)",
    },
    installTitle: "So installierst du sie",
    install: {
      windows: {
        title: "Installation unter Windows",
        stepsHtml: [
          "Starte <code>hydrodrag-setup-windows-x64.exe</code>. Hydrodrag wird nur für deinen Benutzer installiert und braucht deshalb keine Administratorrechte.",
          "Wenn Windows SmartScreen meldet, dass es die App nicht erkennt (sie ist noch nicht code-signiert), klick auf <b>Weitere Informationen</b> und dann auf <b>Trotzdem ausführen</b>.",
          "Öffne Hydrodrag über das Startmenü, die Desktopverknüpfung oder indem du in der Windows-Suche nach <b>Hydrodrag</b> suchst.",
          "Lieber gar nichts installieren? Entpack <code>hydrodrag-windows-x64.zip</code> in einen beliebigen Ordner und starte <code>hydrodrag.exe</code>.",
        ],
      },
      linux: {
        title: "Installation unter Linux",
        stepsHtml: [
          "Mach das AppImage ausführbar: mit <code>chmod +x hydrodrag-linux-x86_64.AppImage</code>, oder öffne die <b>Eigenschaften</b> der Datei und aktiviere <b>Datei als Programm ausführen</b>.",
          "Doppelklick darauf, oder starte es im Terminal mit <code>./hydrodrag-linux-x86_64.AppImage</code>. Installiert wird nichts: Um Hydrodrag zu entfernen, lösch einfach die Datei.",
          "Lieber ein normales Archiv? Entpack <code>hydrodrag-linux-x64.tar.gz</code> und starte <code>hydrodrag</code> aus dem Ordner.",
        ],
      },
      macos: {
        title: "Installation unter macOS",
        stepsHtml: [
          "Öffne <code>hydrodrag-macos-universal.dmg</code> und zieh <b>Hydrodrag</b> in den Ordner <b>Programme</b>. Dieselbe App läuft auf Macs mit Apple Silicon und mit Intel.",
          "Die App ist noch nicht von Apple notarisiert, deshalb blockiert macOS den ersten Start. Klick mit der rechten Maustaste (oder bei gedrückter Control-Taste) in Programme auf Hydrodrag, wähl <b>Öffnen</b> und dann noch einmal <b>Öffnen</b>.",
          "Kein „Öffnen“-Button (ab macOS 15)? Geh zu <b>Systemeinstellungen → Datenschutz &amp; Sicherheit</b>, scroll nach unten und klick auf <b>Dennoch öffnen</b>. Danach startet sie wie jede andere App.",
        ],
      },
    },
    allReleases: "Alle Versionen →",
  },

  contact: {
    eyebrow: "Kontakt",
    title: "Fragen, Ideen, eine Haltung, die falsch aussieht?",
    lede: "Schreib mir. Ich bin selbst Schwimmer, deshalb ist Feedback von anderen Schwimmern und Trainern das Wertvollste, was du mir schicken kannst.",
    email: "E-Mail",
    at: "at",
    licenseEyebrow: "Lizenz",
    licenseHtml: (href: string) =>
      `Jeder darf Hydrodrag herunterladen, nutzen, den Code lesen und weitergeben, solange es nicht zu kommerziellen Zwecken geschieht. Du willst es kommerziell nutzen, etwa in einem bezahlten Produkt, Dienst oder Trainingsprogramm? Schreib mir vorher. Lies <a href="${href}">die Lizenz in einfachen Worten</a>.`,
  },

  footer: {
    tagline: "Kostenlos für nichtkommerzielle Nutzung · von einem Schwimmer gemacht, in Rust",
    terms: "Nutzungsbedingungen",
    license: "Lizenz",
    source: "Quellcode auf GitHub",
  },

  appShot: {
    alt: "Hydrodrag: ein Schwimmer in enger Streckung in 0,6 m Tiefe mit einer Widerstands-Heatmap, Gelenkreglern links und einer Aufschlüsselung des Widerstands rechts.",
    notes: [
      {
        title: "Jedes Gelenk einstellen",
        text: "Nacken, Wirbelsäule, Schultern, Ellbogen, Handgelenke, Hüften, Knie und Sprunggelenke, alle innerhalb anatomischer Grenzen. Der symmetrische Modus spiegelt links und rechts.",
      },
      { title: "Schwimmen einstellen", text: "Geschwindigkeit mit Zeit pro 100 m, Gleittiefe, Nick-, Roll- und Gierwinkel." },
      {
        title: "Live-Heatmap des Widerstands",
        text: "Jede Hautstelle wird nach dem Widerstand eingefärbt, den sie erzeugt. Abgeschirmte Bereiche, etwa ein zwischen den Armen eingezogener Kopf, bleiben kühl.",
      },
      { title: "Gesamtwiderstand", text: "In Newton, aufgeteilt in Form-, Wellen- und Reibungswiderstand, mit der Leistung, die du für das Tempo brauchst." },
      { title: "Woher er kommt", text: "Jedes Körperteil nach seinem Anteil sortiert. Fahr mit der Maus darüber, und es leuchtet in 3D auf." },
      { title: "Widerstand nach Tempo", text: "Die Kurve der aktuellen Haltung, vom lockeren Gleiten bis zum Sprinttempo." },
    ],
  },

  explorer: {
    speed: "Gleitgeschwindigkeit",
    pace: "Zeit",
    form: "Form",
    formText: "Druck auf Flächen, die der Strömung zugewandt sind",
    wave: "Wellen",
    waveText: "Energie, die beim Erzeugen von Wellen nahe der Oberfläche verloren geht",
    friction: "Reibung",
    frictionText: "Wasser, das an der Haut entlangreibt",
    reference: "Referenz",
    tooltip: "{drag} N bei {speed} m/s, etwa {watts} W, um es zu halten",
    foot: (height: string, mass: string) =>
      `Modellwerte für einen Schwimmer mit ${height} m und ${mass} kg, passives Gleiten. Fahr über eine Zeile, um die Haltung zu sehen.`,
    tposeHtml: (ratio: string) =>
      ` Eine T-Haltung käme auf das <b class="hot">${ratio}-Fache</b> einer engen Streckung, deshalb fehlt sie im Diagramm.`,
    presets: {
      "Tight streamline": {
        name: "Enge Streckung",
        description: "Arme hinter dem Kopf zusammengedrückt, Hände übereinander, Zehen gestreckt. Gleittiefe 0,6 m.",
      },
      "Streamline at surface": {
        name: "Streckung an der Oberfläche",
        description: "Dieselbe Streckung, aber an der Oberfläche: Wellenwiderstand kommt hinzu.",
      },
      "Streamline, head up": {
        name: "Streckung, Kopf 35° hoch",
        description: "Blick nach vorne statt nach unten: Der Kopf verlässt den Windschatten der Arme.",
      },
      "Arms at sides": {
        name: "Arme seitlich",
        description: "Gleiten mit den Armen am Körper (Position beim Tauchzug im Brustschwimmen).",
      },
      "Loose streamline": {
        name: "Lockere Streckung",
        description: "Arme auseinander, Ellbogen und Handgelenke gebeugt, Zehen nicht gestreckt.",
      },
      "Freestyle glide (one arm)": {
        name: "Kraulgleiten (ein Arm)",
        description: "Führender Arm gestreckt, der andere am Körper, an der Oberfläche.",
      },
      "Streamline, knees bent": {
        name: "Streckung, Knie gebeugt",
        description: "Streckung mit abgesenkten Knien wie zu Beginn eines Beinschlags.",
      },
    },
  },

  swimmer: {
    aria: "Ein Schwimmer gleitet in Streckung. Strömungslinien teilen sich um den Körper; Brust und Kopf leuchten am stärksten.",
    torso: "Rumpf",
    head: "Kopf",
  },

  legal: {
    back: "Zurück zu Hydrodrag",
    updated: "Zuletzt aktualisiert",
    date: "20. Dezember 2026",
    translationNote:
      "Diese Übersetzung dient nur der Bequemlichkeit. Bei Abweichungen gilt die englische Fassung.",
  },

  terms: {
    title: "Nutzungsbedingungen · Hydrodrag",
    description: "Die Bedingungen für die Nutzung der Hydrodrag-App und dieser Website, in einfachen Worten.",
    eyebrow: "Nutzungsbedingungen",
    heading: "Das Kleingedruckte, kurz gehalten.",
    lede: "Diese Bedingungen gelten für die Desktop-App Hydrodrag und diese Website. Wenn du eines davon herunterlädst oder nutzt, stimmst du ihnen zu. Wenn nicht, nutze sie bitte nicht.",
    sections: [
      {
        title: "Wer Hydrodrag macht",
        html: "<p>Hydrodrag ist ein unabhängiges Projekt von Luis Varela, einem Schwimmer, der Software schreibt. Es ist kein Firmenprodukt, und es steckt kein kostenpflichtiger Dienst dahinter.</p>",
      },
      {
        title: "Die Lizenz",
        html: '<p>Deine Rechte, die App zu nutzen, zu kopieren, weiterzugeben und zu verändern, ergeben sich aus der <a href="{license}">PolyForm Noncommercial License 1.0.0</a>. Kurz gesagt: Jede nichtkommerzielle Nutzung ist kostenlos. Wer Hydrodrag verkaufen, in ein kostenpflichtiges Produkt oder einen Dienst einbauen oder im bezahlten Training oder in der Beratung einsetzen will, braucht eine eigene schriftliche Lizenz von mir.</p>',
      },
      {
        title: "Schätzungen, keine Ratschläge",
        html: "<p>Hydrodrag nutzt ein vereinfachtes Echtzeitmodell. Es ist weder numerische Strömungsmechanik noch eine Labormessung, und die absoluten Zahlen sind Schätzungen. Das Modell ist dafür gebaut, eine Haltung mit einer anderen zu vergleichen.</p><p>Nichts in der App oder auf dieser Website ist medizinischer Rat, Trainings- oder Sicherheitsberatung. Sprich mit einem qualifizierten Trainer oder Arzt, bevor du dein Training änderst, und übe Atemanhalten oder lange Unterwasserphasen nie allein.</p>",
      },
      {
        title: "Faire Nutzung von App und Website",
        html: "<ul><li>Entferne oder ändere keine Urheberrechts- und Lizenzhinweise.</li><li>Gib eine veränderte Version nicht als das offizielle Hydrodrag aus und behaupte nicht, dass ich sie unterstütze, wenn das nicht stimmt.</li><li>Nutze diese Website oder Kopien der App nicht, um Schadsoftware zu verbreiten oder anderen zu schaden.</li></ul>",
      },
      {
        title: "Downloads und Updates",
        html: '<p>Offizielle Downloads gibt es nur auf der <a href="{releases}">Release-Seite auf GitHub</a>, auf die die Buttons dieser Website verlinken. Eine Kopie von anderswo könnte verändert worden sein.</p><p>Die App ist noch nicht code-signiert, daher können Windows und macOS vor dem Start warnen. Updates sind nicht garantiert: Funktionen können sich ändern, und das Projekt kann jederzeit enden.</p>',
      },
      {
        title: "Deine Daten",
        html: "<p>Die App funktioniert offline. Es gibt kein Konto und keine Telemetrie, und sie sendet nichts über das Internet. Deine Szenarien werden als Dateien auf deinem eigenen Computer gespeichert, und du entscheidest, wer sie bekommt.</p><p>Diese Website verwendet keine Cookies und keine Analysewerkzeuge. Sie merkt sich nur deine Sprachwahl in deinem eigenen Browser. Die Unternehmen, die die Website und die Downloads hosten (Cloudflare und GitHub), können technische Protokolle wie IP-Adressen nach ihren eigenen Datenschutzrichtlinien speichern. Wenn du mir schreibst, nutze ich deine Adresse nur, um zu antworten.</p>",
      },
      {
        title: "Keine Gewährleistung",
        html: "<p>Soweit gesetzlich zulässig, werden Hydrodrag und diese Website so bereitgestellt, wie sie sind, ohne jede Gewährleistung oder Garantie, auch nicht dafür, dass sie genau, fehlerfrei oder für einen bestimmten Zweck geeignet sind.</p>",
      },
      {
        title: "Haftungsbeschränkung",
        html: "<p>Soweit gesetzlich zulässig, hafte ich nicht für Schäden oder Verluste, die aus der Nutzung oder der Unmöglichkeit der Nutzung der App, ihrer Ergebnisse oder dieser Website entstehen. Nichts in diesen Bedingungen schränkt Rechte ein, die nach dem Recht deines Landes nicht eingeschränkt werden dürfen.</p>",
      },
      {
        title: "Änderungen dieser Bedingungen",
        html: "<p>Ich kann diese Bedingungen aktualisieren, wenn das Projekt wächst. Das Datum oben auf dieser Seite zeigt die aktuelle Fassung. Wenn du Hydrodrag nach einer Änderung weiter nutzt, gelten die neuen Bedingungen.</p>",
      },
    ],
    contactTitle: "Kontakt",
    contactText: "Fragen zu diesen Bedingungen? Schreib mir oder eröffne ein Issue auf GitHub.",
  },

  license: {
    title: "Lizenz · Hydrodrag",
    description: "Hydrodrag ist unter der PolyForm Noncommercial License 1.0.0 kostenlos für nichtkommerzielle Nutzung.",
    eyebrow: "Lizenz",
    heading: "Kostenlos für nichtkommerzielle Nutzung.",
    lede: "Hydrodrag steht unter der PolyForm Noncommercial License 1.0.0. Hier steht in einfachen Worten, was das bedeutet, gefolgt vom vollständigen Lizenztext.",
    canTitle: "Du darfst",
    can: [
      "Es kostenlos herunterladen und nutzen: allein, mit deinem Team oder Verein, in der Schule oder für die Forschung.",
      "Den Quellcode lesen und studieren.",
      "Kopien an andere weitergeben, solange die Lizenz und der Urheberrechtshinweis dabei sind.",
      "Es verändern und darauf aufbauen, zu nichtkommerziellen Zwecken.",
    ],
    needTitle: "Du brauchst eine Erlaubnis, um",
    need: [
      "Hydrodrag oder eine veränderte Version davon zu verkaufen.",
      "Es in ein kostenpflichtiges Produkt oder einen Dienst einzubauen.",
      "Es im bezahlten Training, in der Beratung oder für andere kommerzielle Arbeit zu nutzen.",
    ],
    commercialTitle: "Kommerzielle Lizenz",
    commercialText: "Du willst Hydrodrag kommerziell nutzen? Schreib mir vorher, dann finden wir eine Lizenz.",
    noticeTitle: "Pflichthinweis",
    fullTitle: "Vollständiger Lizenztext",
    fullNote: "Der offizielle Text ist auf Englisch, und nur die englische Fassung ist rechtsverbindlich.",
    disclaimer: "Diese Zusammenfassung soll helfen, ist aber keine Rechtsberatung und ersetzt nicht den folgenden Lizenztext.",
  },
};
