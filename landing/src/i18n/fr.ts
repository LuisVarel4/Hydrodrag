import type { Dict } from "./en";

export const fr: Dict = {
  langLabel: "Langue",

  motion: {
    label: "Animations",
    hint: "Désactivez les animations pour une page plus légère et plus rapide",
  },

  meta: {
    title: "Hydrodrag — Voyez d'où vient votre traînée en natation",
    description:
      "Application 3D gratuite pour nageurs et entraîneurs : placez un corps dans l'eau et voyez ce qui le freine. Pour Windows, Linux et macOS, même hors ligne.",
  },

  nav: {
    home: "Accueil Hydrodrag",
    app: "L'application",
    explore: "Comparer les positions",
    video: "Démo",
    model: "Le modèle",
    contact: "Contact",
    github: "GitHub",
  },

  hero: {
    eyebrow: "Gratuit · code sur GitHub · pour nageurs et entraîneurs",
    titleHtml: "Voyez d'où vient votre <em>traînée</em>.",
    lede: "Placez un corps 3D dans l'eau, réglez la vitesse et la profondeur, et une carte thermique en direct montre quelles parties de vous vous freinent le plus. Bougez une articulation et les chiffres changent aussitôt.",
    downloadAny: "Obtenir l'application de bureau",
    source: "Voir le code source",
    hint: "touchez l'eau",
  },

  app: {
    eyebrow: "L'application",
    title: "Faite pour les nageurs, pas pour les ingénieurs.",
    lede: "Aucune configuration, aucun maillage, aucune simulation à attendre. Tout ce qui suit se met à jour pendant que vous déplacez un curseur.",
  },

  lanes: {
    eyebrow: "Et dans les lignes suivantes",
    title: "De petits changements, mesurés.",
    lane: "Ligne",
    items: [
      {
        title: "La profondeur change tout",
        text: "Glissez en surface ou à 0,6 m et regardez la traînée de vague monter et descendre. C'est pour cela que la phase sous l'eau après chaque mur est la partie la plus rapide de la course.",
        statNote: "même position profilée à 0,15 m au lieu de 0,6 m",
      },
      {
        title: "Épinglez une référence",
        text: "Épinglez votre meilleure position profilée. Chaque changement ensuite affiche la différence en newtons et en pourcentage, au total et par partie du corps.",
        statNote: "lever la tête de 35° pour regarder devant",
      },
      {
        title: "Votre corps, vos chiffres",
        text: "Réglez la taille, la masse et les proportions des bras, des jambes, du tronc et des épaules. Voyez la surface frontale, la surface de traînée (CdA) et la puissance nécessaire pour tenir une allure.",
        statNote: "",
      },
      {
        title: "Enregistrez, partagez",
        text: "Les scénarios s'enregistrent dans de petits fichiers JSON. Copiez-en un dans le presse-papiers et envoyez-le à votre entraîneur ou à un coéquipier pour qu'il l'ouvre sur son ordinateur.",
        statNote: "",
      },
    ],
  },

  how: {
    eyebrow: "Comment ça marche",
    title: "Une longueur, quatre étapes.",
    lede: "De « je pense que ma position profilée est bonne » à « ma tête me coûte 15 N ».",
    steps: [
      { title: "Coulée", text: "Choisissez une position : profilée serrée, tête relevée, bras le long du corps, genoux fléchis, glisse sur un bras." },
      { title: "Réglez la nage", text: "Vitesse, profondeur, tangage et roulis. L'allure aux 100 m se met à jour au fur et à mesure." },
      { title: "Bougez le corps", text: "Déplacez les curseurs des articulations et voyez la carte thermique et les totaux réagir instantanément." },
      { title: "Touchez le mur", text: "Épinglez une référence, comparez, enregistrez le scénario et partagez-le." },
    ],
  },

  explore: {
    eyebrow: "Comparer les positions",
    title: "Ce que coûte une tête relevée de 35°.",
    lede: "Les mêmes chiffres que ceux de l'application. Faites varier la vitesse et voyez la traînée croître à peu près avec son carré.",
  },

  video: {
    eyebrow: "En action",
    title: "Moins d'une minute dans l'app.",
    lede: "Des positions figées vues sous tous les angles, avec la traînée de chaque partie du corps. En déplaçant le curseur de profondeur, la traînée de vague apparaît quand le nageur atteint la surface. À la fin, un aperçu rapide des nages animées.",
    alt: "Enregistrement d'écran de Hydrodrag : un nageur 3D en streamline, tête relevée, en T et en glisse sur un bras, vu sous plusieurs angles et coloré selon la traînée, suivi de courts extraits de crawl et de papillon.",
    caption: "Enregistré avec Hydrodrag v0.2.0 sous Windows. Sans son.",
  },

  model: {
    eyebrow: "Le modèle",
    title: "Assez rapide pour suivre vos mains.",
    lede: "Hydrodrag utilise un modèle d'ingénierie en temps réel, choisi pour que les chiffres se mettent à jour pendant que vous déplacez un curseur.",
    formTerm: "Traînée de forme",
    formText:
      "La pression d'impact sur les surfaces face à l'écoulement, plus l'aspiration dans le sillage derrière elles. Un tampon de profondeur le long de l'écoulement détermine quelles surfaces sont abritées par celles de devant.",
    frictionTerm: "Frottement de la peau",
    frictionText: "La ligne de frottement ITTC-57, avec un facteur de forme pour un corps profilé.",
    waveTerm: "Traînée de vague",
    waveText: "Maximale près de la surface, autour de la vitesse de coque, elle s'estompe en dessous d'environ 0,6 m.",
    calibrationTerm: "Calibrage",
    calibrationText: (newtons: string) =>
      `Une position profilée serrée à 2 m/s donne ${newtons} N, dans la plage publiée de 50 à 80 N de traînée passive chez les nageurs d'élite.`,
    limitsHtml:
      "<b>Limites honnêtes.</b> Ce n'est pas de la CFD. Les valeurs absolues sont des estimations ; le modèle est conçu pour comparer une position à une autre. Les cycles de nage animés, propulsion comprise, sont eux aussi des estimations quasi stationnaires.",
    tech: "Écrit en Rust avec le moteur Bevy. Un seul programme, environ 60 i/s sur une carte graphique intégrée.",
  },

  faq: {
    eyebrow: "Questions",
    title: "Réponses rapides.",
    items: (n: { tight: string; headUp: string; surface: string }) => [
      {
        q: "Qu'est-ce que Hydrodrag ?",
        a: "Hydrodrag est une application de bureau gratuite qui montre d'où vient la traînée d'un nageur. Vous placez un corps 3D dans l'eau, réglez la vitesse et la profondeur, et une carte de chaleur en direct et une liste des parties du corps montrent ce qui crée le plus de résistance, en newtons et en pourcentage. Elle s'adresse aux nageurs, aux entraîneurs et à tous ceux que la technique de nage intéresse.",
      },
      {
        q: "Hydrodrag est-il gratuit ?",
        a: "Oui. Tout usage non commercial est gratuit, y compris l'entraînement personnel, les clubs, les écoles et la recherche, sans compte, publicité ni abonnement. Un usage commercial, comme l'entraînement rémunéré ou un produit payant, demande une autorisation préalable.",
      },
      {
        q: "Sur quels ordinateurs fonctionne-t-il ?",
        a: "Windows 10 et 11 (64 bits), Linux 64 bits, et macOS 11 ou version ultérieure sur les Mac Apple silicon et Intel. Il n'existe pas de version pour téléphone, tablette ou navigateur. L'interface de l'application est en anglais.",
      },
      {
        q: "Fonctionne-t-il hors ligne, et collecte-t-il des données ?",
        a: "Il fonctionne hors ligne une fois téléchargé. Il n'y a pas de télémétrie, et vos positions et vos nages sont enregistrées sous forme de fichiers sur votre propre ordinateur.",
      },
      {
        q: "Qu'est-ce qui freine le plus un nageur ?",
        a: `Trois choses s'additionnent : la traînée de forme (la pression de l'eau sur les surfaces face à l'écoulement), la traînée de vague près de la surface et le frottement de la peau. La position les change beaucoup. Dans le modèle de Hydrodrag, à 2 m/s, lever la tête de 35° en position profilée augmente la traînée totale de ${n.headUp}, et glisser à 0,15 m de profondeur au lieu de 0,6 m l'augmente de ${n.surface}.`,
      },
      {
        q: "Les chiffres sont-ils précis ?",
        a: `Ce sont des estimations issues d'un modèle d'ingénierie en temps réel, pas de la CFD ni une mesure en laboratoire. Une position profilée serrée à 2 m/s donne ${n.tight} N, dans la plage de 50 à 80 N publiée pour les nageurs d'élite. Servez-vous-en pour comparer une position à une autre plutôt que pour obtenir des totaux exacts.`,
      },
      {
        q: "Peut-il montrer des cycles de nage complets, pas seulement une glisse ?",
        a: "Oui. Il anime le crawl, le dos, la brasse, le papillon et l'ondulation sous l'eau, et trace la traînée et la propulsion tout au long du cycle. Vous pouvez modifier les nages, en comparer deux et les partager sous forme de fichiers.",
      },
    ],
  },

  download: {
    version: (v: string) => `Version ${v}`,
    latest: "Dernière version",
    count: (n: string) => `${n} téléchargements`,
    title: "Téléchargez Hydrodrag.",
    lede: "Gratuit pour un usage personnel, en club ou à l'école. Pas de droits administrateur, pas de compte, et tout fonctionne hors ligne.",
    forOs: (os: string) => `Télécharger pour ${os}`,
    systems: {
      windows: "Windows 10/11, 64 bits",
      linux: "Linux, 64 bits (x86-64)",
      macos: "macOS, Apple silicon et Intel",
      all: "Windows · Linux · macOS",
    },
    alt: {
      windows: ".zip portable",
      linux: "Archive .tar.gz",
    },
    mobileNote:
      "Hydrodrag est une application de bureau. Ouvrez cette page sur un ordinateur Windows, Linux ou Mac pour l'installer, ou choisissez un fichier ci-dessous.",
    allTitle: "Tous les téléchargements",
    formats: {
      installer: "Installateur (.exe)",
      zip: "Portable (.zip)",
      appImage: "AppImage",
      tarGz: "Archive (.tar.gz)",
      dmg: "Image disque (.dmg)",
    },
    installTitle: "Installation",
    install: {
      windows: {
        title: "Installer sous Windows",
        stepsHtml: [
          "Lancez <code>hydrodrag-setup-windows-x64.exe</code>. L'installation se fait pour votre utilisateur uniquement, sans droits administrateur.",
          "Si Windows SmartScreen indique ne pas reconnaître l'application (elle n'est pas encore signée), cliquez sur <b>Informations complémentaires</b> puis sur <b>Exécuter quand même</b>.",
          "Ouvrez Hydrodrag depuis le menu Démarrer, le raccourci du bureau ou en cherchant <b>Hydrodrag</b> dans la recherche Windows.",
          "Vous préférez ne rien installer ? Décompressez <code>hydrodrag-windows-x64.zip</code> où vous voulez et lancez <code>hydrodrag.exe</code>.",
        ],
      },
      linux: {
        title: "Installer sous Linux",
        stepsHtml: [
          "Rendez l'AppImage exécutable : lancez <code>chmod +x hydrodrag-linux-x86_64.AppImage</code>, ou ouvrez les <b>Propriétés</b> du fichier et cochez <b>Autoriser l'exécution du fichier comme un programme</b>.",
          "Double-cliquez dessus, ou démarrez-le depuis un terminal avec <code>./hydrodrag-linux-x86_64.AppImage</code>. Rien n'est installé : pour retirer Hydrodrag, supprimez le fichier.",
          "Vous préférez une archive classique ? Décompressez <code>hydrodrag-linux-x64.tar.gz</code> et lancez <code>hydrodrag</code> depuis le dossier.",
        ],
      },
      macos: {
        title: "Installer sous macOS",
        stepsHtml: [
          "Ouvrez <code>hydrodrag-macos-universal.dmg</code> et faites glisser <b>Hydrodrag</b> dans <b>Applications</b>. La même application tourne sur les Mac Apple silicon et Intel.",
          "L'application n'est pas encore notariée par Apple, donc macOS bloque le premier lancement. Faites un clic droit (ou Contrôle-clic) sur Hydrodrag dans Applications, choisissez <b>Ouvrir</b>, puis <b>Ouvrir</b> à nouveau.",
          "Pas de bouton Ouvrir (macOS 15 et versions ultérieures) ? Allez dans <b>Réglages Système → Confidentialité et sécurité</b>, faites défiler vers le bas et cliquez sur <b>Ouvrir quand même</b>. Ensuite, elle s'ouvre comme n'importe quelle autre application.",
        ],
      },
    },
    allReleases: "Toutes les versions →",
  },

  contact: {
    eyebrow: "Contact",
    title: "Des questions, des idées, une position qui semble fausse ?",
    lede: "Écrivez-moi. Je suis nageur, alors les retours d'autres nageurs et entraîneurs sont ce que vous pouvez m'envoyer de plus utile.",
    email: "E-mail",
    at: "arobase",
    licenseEyebrow: "Licence",
    licenseHtml: (href: string) =>
      `Tout le monde peut télécharger Hydrodrag, l'utiliser, lire le code et le partager, tant que ce n'est pas à des fins commerciales. Vous voulez l'utiliser commercialement, par exemple dans un produit, un service ou un programme d'entraînement payant ? Écrivez-moi d'abord. Lisez <a href="${href}">la licence en termes simples</a>.`,
  },

  footer: {
    tagline: "Gratuit pour un usage non commercial · fait par un nageur, en Rust",
    terms: "Conditions générales",
    license: "Licence",
    source: "Code source sur GitHub",
  },

  appShot: {
    alt: "Hydrodrag : un nageur en position profilée serrée à 0,6 m de profondeur avec une carte thermique de la traînée, les curseurs des articulations à gauche et la répartition de la traînée à droite.",
    notes: [
      {
        title: "Réglez chaque articulation",
        text: "Cou, colonne, épaules, coudes, poignets, hanches, genoux et chevilles, tous dans les limites anatomiques. Le mode symétrique reproduit la gauche sur la droite.",
      },
      { title: "Réglez la nage", text: "Vitesse avec l'allure aux 100 m, profondeur de glisse, tangage, roulis et lacet." },
      {
        title: "Carte thermique en direct",
        text: "Chaque zone de peau est colorée selon la traînée qu'elle crée. Les zones abritées, comme une tête rentrée entre les bras, restent froides.",
      },
      { title: "Traînée totale", text: "En newtons, répartie entre forme, vague et frottement, avec la puissance nécessaire pour tenir l'allure." },
      { title: "D'où elle vient", text: "Chaque partie du corps classée selon sa part. Survolez-en une et elle s'illumine en 3D." },
      { title: "Traînée selon la vitesse", text: "La courbe de la position actuelle, d'une glisse tranquille à la vitesse de sprint." },
    ],
  },

  explorer: {
    speed: "Vitesse de glisse",
    pace: "allure",
    form: "Forme",
    formText: "pression sur les surfaces face à l'écoulement",
    wave: "Vague",
    waveText: "énergie perdue à former des vagues près de la surface",
    friction: "Frottement",
    frictionText: "l'eau qui frotte le long de la peau",
    reference: "référence",
    tooltip: "{drag} N à {speed} m/s, environ {watts} W pour la tenir",
    foot: (height: string, mass: string) =>
      `Résultats du modèle pour un nageur de ${height} m et ${mass} kg, en glisse passive. Survolez une ligne pour voir la position.`,
    tposeHtml: (ratio: string) =>
      ` Une position en T coûterait <b class="hot">${ratio}×</b> une position profilée serrée, elle n'apparaît donc pas sur le graphique.`,
    presets: {
      "Tight streamline": {
        name: "Position profilée serrée",
        description: "Bras serrés derrière la tête, mains superposées, pointes de pied tendues. Profondeur de glisse 0,6 m.",
      },
      "Streamline at surface": {
        name: "Position profilée en surface",
        description: "La même position, mais en surface : la traînée de vague apparaît.",
      },
      "Streamline, head up": {
        name: "Profilée, tête relevée de 35°",
        description: "Regard vers l'avant plutôt que vers le bas : la tête sort de l'abri des bras.",
      },
      "Arms at sides": {
        name: "Bras le long du corps",
        description: "Glisse avec les bras le long du corps (position de la coulée de brasse).",
      },
      "Loose streamline": {
        name: "Position profilée relâchée",
        description: "Bras écartés, coudes et poignets fléchis, pieds non tendus.",
      },
      "Freestyle glide (one arm)": {
        name: "Glisse de crawl (un bras)",
        description: "Bras avant tendu, l'autre le long du corps, en surface.",
      },
      "Streamline, knees bent": {
        name: "Profilée, genoux fléchis",
        description: "Position profilée avec les genoux descendus, comme au début d'un battement.",
      },
    },
  },

  swimmer: {
    aria: "Un nageur qui glisse en position profilée. Les lignes d'écoulement se séparent autour du corps ; la poitrine et la tête sont les plus chaudes.",
    torso: "Tronc",
    head: "Tête",
  },

  legal: {
    back: "Retour à Hydrodrag",
    updated: "Dernière mise à jour",
    date: "20 décembre 2026",
    translationNote:
      "Cette traduction est fournie pour votre commodité. En cas de divergence, la version anglaise prévaut.",
  },

  notFound: {
    title: "Page introuvable · Hydrodrag",
    description: "Cette page n'existe pas sur le site de Hydrodrag.",
    heading: "Hors de la ligne d'eau.",
    text: "Il n'y a pas de page à cette adresse. Elle a peut-être été déplacée, ou le lien contient une faute de frappe.",
  },

  terms: {
    title: "Conditions générales · Hydrodrag",
    description:
      "Les conditions d'utilisation de l'application Hydrodrag et de ce site, en termes simples : licence, téléchargements, données, estimations et responsabilité.",
    eyebrow: "Conditions générales",
    heading: "Les petites lignes, en bref.",
    lede: "Ces conditions couvrent l'application de bureau Hydrodrag et ce site web. En téléchargeant ou en utilisant l'un ou l'autre, vous les acceptez. Si ce n'est pas le cas, merci de ne pas les utiliser.",
    sections: [
      {
        title: "Qui fait Hydrodrag",
        html: "<p>Hydrodrag est un projet indépendant de Luis Varela, un nageur qui écrit des logiciels. Ce n'est pas le produit d'une entreprise, et aucun service payant ne se cache derrière.</p>",
      },
      {
        title: "La licence",
        html: '<p>Vos droits d\'utiliser, copier, partager et modifier l\'application viennent de la <a href="{license}">licence PolyForm Noncommercial 1.0.0</a>. En bref : tout usage non commercial est gratuit. Vendre Hydrodrag, l\'intégrer à un produit ou service payant, ou l\'utiliser pour de l\'entraînement ou du conseil rémunéré nécessite une licence écrite distincte de ma part.</p>',
      },
      {
        title: "Des estimations, pas des conseils",
        html: "<p>Hydrodrag utilise un modèle simplifié en temps réel. Ce n'est ni de la mécanique des fluides numérique ni une mesure en laboratoire, et les valeurs absolues sont des estimations. Le modèle est conçu pour comparer une position à une autre.</p><p>Rien dans l'application ni sur ce site ne constitue un conseil médical, d'entraînement ou de sécurité. Parlez à un entraîneur ou à un médecin qualifié avant de modifier votre entraînement, et ne pratiquez jamais l'apnée ni de longues coulées sous l'eau seul.</p>",
      },
      {
        title: "Bon usage de l'application et du site",
        html: "<ul><li>Ne supprimez pas et ne modifiez pas les mentions de droit d'auteur et de licence.</li><li>Ne faites pas passer une version modifiée pour le Hydrodrag officiel, et ne prétendez pas que je la soutiens si ce n'est pas le cas.</li><li>N'utilisez pas ce site ni des copies de l'application pour diffuser des logiciels malveillants ou nuire à autrui.</li></ul>",
      },
      {
        title: "Téléchargements et mises à jour",
        html: '<p>Les téléchargements officiels proviennent uniquement de la <a href="{releases}">page des versions sur GitHub</a>, vers laquelle pointent les boutons de ce site. Une copie obtenue ailleurs a pu être modifiée.</p><p>L\'application n\'est pas encore signée, Windows et macOS peuvent donc afficher un avertissement avant de la lancer. Les mises à jour ne sont pas garanties : les fonctionnalités peuvent changer et le projet peut s\'arrêter à tout moment.</p>',
      },
      {
        title: "Vos données",
        html: "<p>L'application fonctionne hors ligne. Il n'y a ni compte ni télémétrie, et elle n'envoie rien sur internet. Vos scénarios sont enregistrés sous forme de fichiers sur votre propre ordinateur, et c'est vous qui décidez à qui les envoyer.</p><p>Ce site n'utilise ni cookies ni outils d'analyse. Il se souvient seulement de votre choix de langue, dans votre propre navigateur. Les entreprises qui hébergent le site et les téléchargements (Cloudflare et GitHub) peuvent conserver des journaux techniques, comme les adresses IP, selon leurs propres politiques de confidentialité. Si vous m'écrivez, j'utilise votre adresse uniquement pour vous répondre.</p>",
      },
      {
        title: "Aucune garantie",
        html: "<p>Dans les limites permises par la loi, Hydrodrag et ce site sont fournis tels quels, sans garantie d'aucune sorte, y compris quant à leur exactitude, à l'absence d'erreurs ou à leur adéquation à un usage particulier.</p>",
      },
      {
        title: "Limitation de responsabilité",
        html: "<p>Dans les limites permises par la loi, je ne suis pas responsable des dommages ou pertes résultant de l'utilisation, ou de l'impossibilité d'utiliser, l'application, ses résultats ou ce site. Rien dans ces conditions ne limite les droits que la loi de votre pays ne permet pas de limiter.</p>",
      },
      {
        title: "Modifications de ces conditions",
        html: "<p>Je peux mettre à jour ces conditions au fil du projet. La date en haut de cette page indique la version la plus récente. Si vous continuez à utiliser Hydrodrag après une modification, les nouvelles conditions s'appliquent.</p>",
      },
    ],
    contactTitle: "Contact",
    contactText: "Des questions sur ces conditions ? Écrivez-moi ou ouvrez une issue sur GitHub.",
  },

  license: {
    title: "Licence · Hydrodrag",
    description:
      "Hydrodrag est gratuit pour un usage non commercial sous licence PolyForm Noncommercial 1.0.0. Vos droits, ce qui demande une autorisation et le texte complet.",
    eyebrow: "Licence",
    heading: "Gratuit pour un usage non commercial.",
    lede: "Hydrodrag est publié sous la licence PolyForm Noncommercial 1.0.0. Voici ce que cela signifie en termes simples, suivi du texte juridique complet.",
    canTitle: "Vous pouvez",
    can: [
      "Le télécharger et l'utiliser gratuitement : seul, avec votre équipe ou votre club, à l'école ou pour la recherche.",
      "Lire et étudier le code source.",
      "En partager des copies, à condition que la licence et la mention de droit d'auteur les accompagnent.",
      "Le modifier et vous en servir comme base, à des fins non commerciales.",
    ],
    needTitle: "Il vous faut une autorisation pour",
    need: [
      "Vendre Hydrodrag ou une version modifiée.",
      "L'intégrer à un produit ou service payant.",
      "L'utiliser pour de l'entraînement, du conseil ou tout autre travail commercial rémunéré.",
    ],
    commercialTitle: "Licence commerciale",
    commercialText: "Vous voulez utiliser Hydrodrag commercialement ? Écrivez-moi d'abord et nous trouverons une licence.",
    noticeTitle: "Mention obligatoire",
    fullTitle: "Texte complet de la licence",
    fullNote: "Le texte officiel est en anglais, et seule la version anglaise a une valeur juridique.",
    disclaimer: "Ce résumé est là pour aider, mais ce n'est pas un conseil juridique et il ne remplace pas le texte de la licence ci-dessous.",
  },
};
