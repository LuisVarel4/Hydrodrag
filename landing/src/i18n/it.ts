import type { Dict } from "./en";

export const it: Dict = {
  langLabel: "Lingua",

  motion: {
    label: "Animazioni",
    hint: "Disattiva le animazioni per una pagina più leggera e veloce",
  },

  meta: {
    title: "Hydrodrag: scopri da dove viene la tua resistenza",
    description:
      "App gratuita per nuotatori, su Windows, Linux e macOS: metti in posa un corpo 3D in acqua e scopri, in tempo reale, quali parti del corpo creano più resistenza.",
  },

  nav: {
    home: "Home di Hydrodrag",
    app: "L'app",
    explore: "Confronta le posizioni",
    strokes: "Stili",
    model: "Il modello",
    contact: "Contatti",
    github: "GitHub",
  },

  hero: {
    eyebrow: "Gratis · codice su GitHub · per nuotatori e allenatori",
    titleHtml: "Scopri da dove viene la tua <em>resistenza</em>.",
    lede: "Metti in posa un corpo 3D in acqua, imposta velocità e profondità, e una mappa di calore in tempo reale ti mostra quali parti di te ti rallentano di più. Muovi un'articolazione e i numeri cambiano subito.",
    downloadAny: "Scarica l'app desktop",
    source: "Guarda il codice",
    hint: "tocca l'acqua",
  },

  app: {
    eyebrow: "L'app",
    title: "Fatta per nuotatori, non per ingegneri.",
    lede: "Niente configurazione, niente mesh, nessuna simulazione da aspettare. Tutto quello che vedi qui sotto si aggiorna mentre muovi un cursore.",
  },

  lanes: {
    eyebrow: "E nelle corsie successive",
    title: "Piccoli cambiamenti, misurati.",
    lane: "Corsia",
    items: [
      {
        title: "La profondità cambia tutto",
        text: "Scivola in superficie o a 0,6 m e guarda la resistenza d'onda salire e scendere. È per questo che la fase subacquea dopo ogni virata è la parte più veloce della gara.",
        statNote: "stessa posizione idrodinamica a 0,15 m invece di 0,6 m",
      },
      {
        title: "Fissa un riferimento",
        text: "Fissa la tua migliore posizione idrodinamica. Ogni cambiamento successivo mostra la differenza in newton e in percentuale, in totale e per parte del corpo.",
        statNote: "alzare la testa di 35° per guardare avanti",
      },
      {
        title: "Il tuo corpo, i tuoi numeri",
        text: "Imposta altezza, massa e proporzioni di braccia, gambe, busto e spalle. Vedi l'area frontale, l'area di resistenza (CdA) e la potenza necessaria per mantenere un ritmo.",
        statNote: "",
      },
      {
        title: "Salva e condividi",
        text: "Gli scenari si salvano come piccoli file JSON. Copiane uno negli appunti e mandalo al tuo allenatore o a un compagno di squadra da aprire sul suo computer.",
        statNote: "",
      },
    ],
  },

  how: {
    eyebrow: "Come funziona",
    title: "Una vasca, quattro passi.",
    lede: "Da «credo che la mia posizione idrodinamica vada bene» a «la mia testa mi costa 15 N».",
    steps: [
      { title: "Spinta", text: "Scegli una posizione: idrodinamica stretta, testa alta, braccia lungo i fianchi, ginocchia piegate, scivolata con un braccio." },
      { title: "Imposta la nuotata", text: "Velocità, profondità, beccheggio e rollio. Il passo sui 100 m si aggiorna mentre procedi." },
      { title: "Muovi il corpo", text: "Trascina i cursori delle articolazioni e guarda la mappa di calore e i totali reagire all'istante." },
      { title: "Tocca il muro", text: "Fissa un riferimento, confronta, salva lo scenario e condividilo." },
    ],
  },

  explore: {
    eyebrow: "Confronta le posizioni",
    title: "Quanto costa alzare la testa di 35°.",
    lede: "Gli stessi numeri che calcola l'app. Sposta la velocità e guarda la resistenza crescere circa con il suo quadrato.",
  },

  strokes: {
    eyebrow: "Cicli di bracciata",
    title: "Dove nasce la resistenza, e dove la spinta.",
    lede: "Ora l'app anima bracciate complete e calcola resistenza e propulsione in ogni momento del ciclo. Scegline una e seguila.",
    picker: "Stile",
    figureAria: "Vista laterale di un nuotatore ({name}) lungo un ciclo di bracciata completo.",
    chartAria:
      "Resistenza e propulsione lungo un ciclo ({name}). Resistenza media {drag} N, propulsione media {prop} N. La resistenza tocca il massimo, {peak} N, al {at} del ciclo.",
    rate: "{n} cicli/min",
    drag: "Resistenza",
    propulsion: "Propulsione",
    meanDrag: "Resistenza media",
    meanPropulsion: "Propulsione media",
    cycleMean: "media del ciclo",
    left: "Braccio e gamba sinistri",
    right: "Braccio e gamba destri",
    phase: "Posizione nel ciclo",
    cycleAxis: "un ciclo completo",
    play: "Riproduci",
    pause: "Pausa",
    speed: "Velocità di riproduzione",
    footHtml:
      "<b>Una stima, non una misura.</b> Le forze sono quasi stazionarie: ogni istante è calcolato come se il corpo restasse fermo in quella forma, alla velocità di nuoto. Così si vede in quale punto della bracciata nascono resistenza e spinta, ma i totali non sono calibrati, quindi le due medie non devono per forza pareggiarsi.",
    items: {
      Freestyle: {
        name: "Stile libero",
        description: "Presa a gomito alto, battuta a sei tempi, respirazione a sinistra a ogni ciclo.",
      },
      Backstroke: {
        name: "Dorso",
        description: "Recupero a braccio teso, trazione laterale a braccio piegato, battuta a sei tempi e rollio marcato.",
      },
      Breaststroke: {
        name: "Rana",
        description: "Divaricata, chiusura con respirazione, braccia lanciate in avanti, calciata a frusta, scivolata.",
      },
      Butterfly: {
        name: "Farfalla",
        description: "Braccia insieme, trazione a buco di serratura, recupero basso e largo, due gambate a delfino e una respirazione per ciclo.",
      },
      "Underwater dolphin kick": {
        name: "Subacquea a delfino",
        description: "Posizione idrodinamica a 0,8 m con un'onda del corpo dal petto alle punte dei piedi, circa due gambate al secondo.",
      },
    } as Record<string, { name: string; description: string }>,
  },

  video: {
    eyebrow: "Guardala in azione",
    title: "Meno di un minuto nell'app.",
    lede: "Bracciate in tempo reale, la telecamera che gira intorno al nuotatore e la resistenza di ogni parte del corpo mentre cambia. Niente è accelerato.",
    alt: "Registrazione dello schermo di Hydrodrag: un nuotatore 3D esegue cicli di stile libero, delfino, rana e dorso mentre il corpo è colorato in base alla resistenza e i grafici si aggiornano.",
    caption: "Registrato con Hydrodrag v0.2.0 su Windows. Senza audio.",
  },

  model: {
    eyebrow: "Il modello",
    title: "Abbastanza veloce da seguire le tue mani.",
    lede: "Hydrodrag usa un modello ingegneristico in tempo reale, scelto perché i numeri si aggiornino mentre muovi un cursore.",
    formTerm: "Resistenza di forma",
    formText:
      "La pressione d'impatto sulle superfici rivolte verso il flusso, più la depressione nella scia dietro di esse. Un buffer di profondità lungo il flusso decide quali superfici sono protette da quelle davanti.",
    frictionTerm: "Attrito della pelle",
    frictionText: "La linea d'attrito ITTC-57, con un fattore di forma per un corpo idrodinamico.",
    waveTerm: "Resistenza d'onda",
    waveText: "È massima vicino alla superficie, intorno alla velocità di carena, e svanisce sotto circa 0,6 m.",
    calibrationTerm: "Calibrazione",
    calibrationText: (newtons: string) =>
      `Una posizione idrodinamica stretta a 2 m/s dà ${newtons} N, nell'intervallo pubblicato di 50–80 N di resistenza passiva per nuotatori d'élite.`,
    limitsHtml:
      "<b>Limiti onesti.</b> Questa non è CFD. I valori assoluti sono stime; il modello è fatto per confrontare una posizione con un'altra. Anche i cicli di bracciata animati, propulsione compresa, sono stime quasi stazionarie.",
    tech: "Scritto in Rust con il motore Bevy. Un unico programma, circa 60 fps con la grafica integrata.",
  },

  download: {
    version: (v: string) => `Versione ${v}`,
    latest: "Ultima versione",
    title: "Scarica Hydrodrag.",
    lede: "Gratis per uso personale, di squadra e scolastico. Niente permessi di amministratore, niente account, e funziona offline.",
    forOs: (os: string) => `Scarica per ${os}`,
    systems: {
      windows: "Windows 10/11, 64 bit",
      linux: "Linux, 64 bit (x86-64)",
      macos: "macOS, Apple silicon e Intel",
      all: "Windows · Linux · macOS",
    },
    alt: {
      windows: ".zip portatile",
      linux: "Archivio .tar.gz",
    },
    mobileNote:
      "Hydrodrag è un'app desktop. Apri questa pagina su un computer Windows, Linux o Mac per installarla, oppure scegli un file qui sotto.",
    allTitle: "Tutti i download",
    formats: {
      installer: "Programma di installazione (.exe)",
      zip: "Portatile (.zip)",
      appImage: "AppImage",
      tarGz: "Archivio (.tar.gz)",
      dmg: "Immagine disco (.dmg)",
    },
    installTitle: "Come installarla",
    install: {
      windows: {
        title: "Installare su Windows",
        stepsHtml: [
          "Avvia <code>hydrodrag-setup-windows-x64.exe</code>. Si installa solo per il tuo utente, quindi non chiede permessi di amministratore.",
          "Se Windows SmartScreen dice di non riconoscere l'app (non è ancora firmata), fai clic su <b>Ulteriori informazioni</b> e poi su <b>Esegui comunque</b>.",
          "Apri Hydrodrag dal menu Start, dal collegamento sul desktop o cercando <b>Hydrodrag</b> nella ricerca di Windows.",
          "Preferisci non installare nulla? Estrai <code>hydrodrag-windows-x64.zip</code> dove vuoi e avvia <code>hydrodrag.exe</code>.",
        ],
      },
      linux: {
        title: "Installare su Linux",
        stepsHtml: [
          "Rendi eseguibile l'AppImage: esegui <code>chmod +x hydrodrag-linux-x86_64.AppImage</code>, oppure apri le <b>Proprietà</b> del file e attiva <b>Consenti l'esecuzione del file come programma</b>.",
          "Fai doppio clic sul file, o avvialo da un terminale con <code>./hydrodrag-linux-x86_64.AppImage</code>. Non viene installato nulla: per rimuovere Hydrodrag basta cancellare il file.",
          "Preferisci un archivio normale? Estrai <code>hydrodrag-linux-x64.tar.gz</code> e avvia <code>hydrodrag</code> dalla cartella.",
        ],
      },
      macos: {
        title: "Installare su macOS",
        stepsHtml: [
          "Apri <code>hydrodrag-macos-universal.dmg</code> e trascina <b>Hydrodrag</b> in <b>Applicazioni</b>. La stessa app funziona sui Mac con Apple silicon e con Intel.",
          "L'app non è ancora autenticata da Apple, quindi macOS ne blocca la prima apertura. Fai clic destro (o Ctrl-clic) su Hydrodrag in Applicazioni, scegli <b>Apri</b> e poi di nuovo <b>Apri</b>.",
          "Non c'è il pulsante Apri (da macOS 15 in poi)? Vai in <b>Impostazioni di Sistema → Privacy e sicurezza</b>, scorri in fondo e fai clic su <b>Apri comunque</b>. Da quel momento si apre come qualsiasi altra app.",
        ],
      },
    },
    allReleases: "Tutte le versioni →",
  },

  contact: {
    eyebrow: "Contatti",
    title: "Domande, idee, una posizione che sembra sbagliata?",
    lede: "Scrivimi. Sono un nuotatore, quindi i commenti di altri nuotatori e allenatori sono la cosa più utile che puoi mandarmi.",
    email: "Email",
    at: "chiocciola",
    licenseEyebrow: "Licenza",
    licenseHtml: (href: string) =>
      `Chiunque può scaricare Hydrodrag, usarlo, leggere il codice e condividerlo, purché non sia per scopi commerciali. Vuoi usarlo commercialmente, per esempio in un prodotto, servizio o programma di allenamento a pagamento? Scrivimi prima. Leggi <a href="${href}">la licenza in parole semplici</a>.`,
  },

  footer: {
    tagline: "Gratis per uso non commerciale · fatto da un nuotatore, in Rust",
    terms: "Termini e condizioni",
    license: "Licenza",
    source: "Codice su GitHub",
  },

  appShot: {
    alt: "Hydrodrag: un nuotatore in posizione idrodinamica stretta a 0,6 m di profondità con una mappa di calore della resistenza, i cursori delle articolazioni a sinistra e la ripartizione della resistenza a destra.",
    notes: [
      {
        title: "Metti in posa ogni articolazione",
        text: "Collo, colonna, spalle, gomiti, polsi, anche, ginocchia e caviglie, tutto entro i limiti anatomici. La modalità simmetrica rispecchia sinistra e destra.",
      },
      { title: "Imposta la nuotata", text: "Velocità con passo sui 100 m, profondità di scivolamento, beccheggio, rollio e imbardata." },
      {
        title: "Mappa di calore in tempo reale",
        text: "Ogni zona della pelle è colorata in base alla resistenza che crea. Le zone protette, come una testa raccolta tra le braccia, restano fredde.",
      },
      { title: "Resistenza totale", text: "In newton, divisa tra forma, onda e attrito, con la potenza necessaria per mantenere il ritmo." },
      { title: "Da dove viene", text: "Ogni parte del corpo in ordine di contributo. Passaci sopra con il mouse e si illumina in 3D." },
      { title: "Resistenza e velocità", text: "La curva della posizione attuale, da una scivolata tranquilla alla velocità di sprint." },
    ],
  },

  explorer: {
    speed: "Velocità di scivolamento",
    pace: "passo",
    form: "Forma",
    formText: "pressione sulle superfici rivolte verso il flusso",
    wave: "Onda",
    waveText: "energia persa nel creare onde vicino alla superficie",
    friction: "Attrito",
    frictionText: "l'acqua che scorre lungo la pelle",
    reference: "riferimento",
    tooltip: "{drag} N a {speed} m/s, circa {watts} W per mantenerla",
    foot: (height: string, mass: string) =>
      `Risultati del modello per un nuotatore di ${height} m e ${mass} kg, in scivolamento passivo. Passa sopra una riga per vedere la posizione.`,
    tposeHtml: (ratio: string) =>
      ` Una posizione a T costerebbe <b class="hot">${ratio}×</b> una posizione idrodinamica stretta, quindi non compare nel grafico.`,
    presets: {
      "Tight streamline": {
        name: "Idrodinamica stretta",
        description: "Braccia strette dietro la testa, mani sovrapposte, punte dei piedi tese. Profondità 0,6 m.",
      },
      "Streamline at surface": {
        name: "Idrodinamica in superficie",
        description: "La stessa posizione, ma in superficie: compare la resistenza d'onda.",
      },
      "Streamline, head up": {
        name: "Idrodinamica, testa alta 35°",
        description: "Sguardo in avanti invece che in basso: la testa esce dall'ombra delle braccia.",
      },
      "Arms at sides": {
        name: "Braccia lungo i fianchi",
        description: "Scivolata con le braccia lungo il corpo (posizione della subacquea a rana).",
      },
      "Loose streamline": {
        name: "Idrodinamica rilassata",
        description: "Braccia separate, gomiti e polsi piegati, piedi non tesi.",
      },
      "Freestyle glide (one arm)": {
        name: "Scivolata a stile libero (un braccio)",
        description: "Braccio avanti disteso, l'altro lungo il fianco, in superficie.",
      },
      "Streamline, knees bent": {
        name: "Idrodinamica, ginocchia piegate",
        description: "Posizione idrodinamica con le ginocchia abbassate come all'inizio di una gambata.",
      },
    },
  },

  swimmer: {
    aria: "Un nuotatore che scivola in posizione idrodinamica. Le linee di flusso si aprono intorno al corpo; petto e testa sono i più caldi.",
    torso: "Busto",
    head: "Testa",
  },

  legal: {
    back: "Torna a Hydrodrag",
    updated: "Ultimo aggiornamento",
    date: "20 dicembre 2026",
    translationNote:
      "Questa traduzione è fornita per comodità. In caso di differenze, prevale la versione inglese.",
  },

  terms: {
    title: "Termini e condizioni · Hydrodrag",
    description: "I termini per usare l'app Hydrodrag e questo sito, in parole semplici.",
    eyebrow: "Termini e condizioni",
    heading: "Le clausole in piccolo, in breve.",
    lede: "Questi termini riguardano l'app desktop Hydrodrag e questo sito web. Scaricando o usando l'una o l'altro, li accetti. Se non sei d'accordo, ti chiedo di non usarli.",
    sections: [
      {
        title: "Chi fa Hydrodrag",
        html: "<p>Hydrodrag è un progetto indipendente di Luis Varela, un nuotatore che scrive software. Non è il prodotto di un'azienda e non c'è alcun servizio a pagamento dietro.</p>",
      },
      {
        title: "La licenza",
        html: '<p>I tuoi diritti di usare, copiare, condividere e modificare l\'app derivano dalla <a href="{license}">licenza PolyForm Noncommercial 1.0.0</a>. In breve: qualsiasi uso non commerciale è gratuito. Vendere Hydrodrag, inserirlo in un prodotto o servizio a pagamento, o usarlo in allenamenti o consulenze a pagamento richiede una licenza scritta separata da parte mia.</p>',
      },
      {
        title: "Stime, non consigli",
        html: "<p>Hydrodrag usa un modello semplificato in tempo reale. Non è fluidodinamica computazionale né una misura di laboratorio, e i valori assoluti sono stime. Il modello è fatto per confrontare una posizione con un'altra.</p><p>Niente nell'app o su questo sito è un consiglio medico, di allenamento o di sicurezza. Parla con un allenatore o un medico qualificato prima di cambiare il tuo modo di allenarti, e non allenarti mai da solo in apnea o in lunghe fasi subacquee.</p>",
      },
      {
        title: "Uso corretto dell'app e del sito",
        html: "<ul><li>Non rimuovere né modificare le note di copyright e di licenza.</li><li>Non spacciare una versione modificata per l'Hydrodrag ufficiale, e non dire che la sostengo se non è così.</li><li>Non usare questo sito o copie dell'app per diffondere malware o danneggiare altre persone.</li></ul>",
      },
      {
        title: "Download e aggiornamenti",
        html: '<p>I download ufficiali provengono solo dalla <a href="{releases}">pagina delle versioni su GitHub</a>, a cui rimandano i pulsanti di questo sito. Una copia presa altrove potrebbe essere stata modificata.</p><p>L\'app non è ancora firmata, quindi Windows e macOS potrebbero mostrare un avviso prima di avviarla. Gli aggiornamenti non sono garantiti: le funzioni possono cambiare e il progetto può fermarsi in qualsiasi momento.</p>',
      },
      {
        title: "I tuoi dati",
        html: "<p>L'app funziona offline. Non c'è nessun account e nessuna telemetria, e non invia nulla su internet. I tuoi scenari vengono salvati come file sul tuo computer, e sei tu a decidere a chi mandarli.</p><p>Questo sito non usa cookie né strumenti di analisi. Ricorda solo la lingua che hai scelto, nel tuo browser. Le aziende che ospitano il sito e i download (Cloudflare e GitHub) possono conservare registri tecnici, come gli indirizzi IP, secondo le loro politiche sulla privacy. Se mi scrivi, uso il tuo indirizzo solo per risponderti.</p>",
      },
      {
        title: "Nessuna garanzia",
        html: "<p>Nei limiti consentiti dalla legge, Hydrodrag e questo sito sono forniti così come sono, senza garanzie di alcun tipo, incluse quelle di accuratezza, assenza di errori o idoneità a uno scopo particolare.</p>",
      },
      {
        title: "Limitazione di responsabilità",
        html: "<p>Nei limiti consentiti dalla legge, non sono responsabile di danni o perdite derivanti dall'uso, o dall'impossibilità di usare, l'app, i suoi risultati o questo sito. Niente in questi termini limita i diritti che la legge del tuo paese non consente di limitare.</p>",
      },
      {
        title: "Modifiche a questi termini",
        html: "<p>Posso aggiornare questi termini man mano che il progetto cresce. La data in cima a questa pagina indica la versione più recente. Se continui a usare Hydrodrag dopo una modifica, valgono i nuovi termini.</p>",
      },
    ],
    contactTitle: "Contatti",
    contactText: "Domande su questi termini? Scrivimi o apri una issue su GitHub.",
  },

  license: {
    title: "Licenza · Hydrodrag",
    description: "Hydrodrag è gratuito per uso non commerciale con la licenza PolyForm Noncommercial 1.0.0.",
    eyebrow: "Licenza",
    heading: "Gratis per uso non commerciale.",
    lede: "Hydrodrag è distribuito con la licenza PolyForm Noncommercial 1.0.0. Ecco cosa significa in parole semplici, seguito dal testo legale completo.",
    canTitle: "Puoi",
    can: [
      "Scaricarlo e usarlo gratis: da solo, con la tua squadra o società, a scuola o per la ricerca.",
      "Leggere e studiare il codice sorgente.",
      "Condividerne copie con altre persone, purché siano accompagnate dalla licenza e dalla nota di copyright.",
      "Modificarlo e costruirci sopra, per scopi non commerciali.",
    ],
    needTitle: "Ti serve un permesso per",
    need: [
      "Vendere Hydrodrag o una sua versione modificata.",
      "Inserirlo in un prodotto o servizio a pagamento.",
      "Usarlo in allenamenti, consulenze o altri lavori commerciali a pagamento.",
    ],
    commercialTitle: "Licenza commerciale",
    commercialText: "Vuoi usare Hydrodrag commercialmente? Scrivimi prima e troveremo una licenza.",
    noticeTitle: "Nota obbligatoria",
    fullTitle: "Testo completo della licenza",
    fullNote: "Il testo ufficiale è in inglese, e solo la versione inglese è legalmente vincolante.",
    disclaimer: "Questo riepilogo serve ad aiutarti, ma non è una consulenza legale e non sostituisce il testo della licenza qui sotto.",
  },
};
