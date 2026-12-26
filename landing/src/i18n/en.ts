// English, the source language. Every other language file has this exact shape
// (the Dict type), so a missing string is a type error, not a blank on the page.
// Strings that end in Html may hold a little markup; they're rendered with set:html.

export const en = {
  langLabel: "Language",

  motion: {
    label: "Animations",
    hint: "Turn the animations off for a lighter, faster page",
  },

  meta: {
    title: "Hydrodrag — See where your swimming drag comes from",
    description:
      "Free 3D swimming drag visualizer for swimmers and coaches. Pose a body, set speed and depth, see what slows you down. Windows, Linux and macOS, works offline.",
  },

  nav: {
    home: "Hydrodrag home",
    app: "The app",
    explore: "Compare poses",
    video: "Demo",
    model: "The model",
    contact: "Contact",
    github: "GitHub",
  },

  hero: {
    eyebrow: "Free · source on GitHub · for swimmers and coaches",
    titleHtml: "See where your <em>drag</em> comes from.",
    lede: "Pose a 3D body in the water, set speed and depth, and a live heatmap shows which parts of you slow you down the most. Move a joint and the numbers change at once.",
    // On phones and tablets, where there's nothing to install.
    downloadAny: "Get the desktop app",
    source: "View the source",
    hint: "touch the water",
  },

  app: {
    eyebrow: "The app",
    title: "Built for swimmers, not engineers.",
    lede: "No setup, no meshing, no waiting for a simulation. Everything below updates while you drag a slider.",
  },

  lanes: {
    eyebrow: "And in the next lanes",
    title: "Small changes, measured.",
    lane: "Lane",
    items: [
      {
        title: "Depth changes everything",
        text: "Glide at the surface or at 0.6 m and watch wave drag rise and fall. It's why the underwater phase off every wall is the fastest part of the race.",
        statNote: "same streamline at 0.15 m instead of 0.6 m",
      },
      {
        title: "Pin a reference",
        text: "Pin your best streamline. Every change after that shows the difference in Newtons and percent, overall and per body part.",
        statNote: "lifting the head 35° to look forward",
      },
      {
        title: "Your body, your numbers",
        text: "Set height, mass, and arm, leg, torso and shoulder proportions. See frontal area, drag area (CdA) and the power needed to hold a pace.",
        statNote: "",
      },
      {
        title: "Save it, send it",
        text: "Scenarios save as small JSON files. Copy one to the clipboard and send it to your coach or teammate to open on their machine.",
        statNote: "",
      },
    ],
  },

  how: {
    eyebrow: "How it works",
    title: "One length, four steps.",
    lede: "From \"I think my streamline is fine\" to \"my head costs me 15 N\".",
    steps: [
      { title: "Push off", text: "Pick a preset: tight streamline, head up, arms at sides, knees bent, one-arm glide." },
      { title: "Set the swim", text: "Speed, depth, pitch and roll. The pace per 100 m updates as you go." },
      { title: "Move the body", text: "Drag the joint sliders and watch the heatmap and the totals react instantly." },
      { title: "Touch the wall", text: "Pin a reference, compare, save the scenario and share it." },
    ],
  },

  explore: {
    eyebrow: "Compare poses",
    title: "What a 35° head lift costs.",
    lede: "The same numbers the app computes. Slide the speed and watch drag grow with roughly the square of it.",
  },

  video: {
    eyebrow: "See it running",
    title: "Under a minute in the app.",
    lede: "Frozen poses seen from every side, with the drag on each part of the body. Drag the depth slider and wave drag appears as the swimmer reaches the surface. At the end, a quick look at the animated strokes.",
    alt: "Screen recording of Hydrodrag: a 3D swimmer held in a streamline, head-up, T-pose and one-arm glide position, seen from several angles and colored by drag, then short freestyle and butterfly clips.",
    caption: "Recorded in Hydrodrag v0.2.0 on Windows. No sound.",
  },

  model: {
    eyebrow: "The model",
    title: "Fast enough to follow your hands.",
    lede: "Hydrodrag uses a real-time engineering model, chosen so the numbers update while you move a slider.",
    formTerm: "Form drag",
    formText:
      "Impact pressure on surfaces facing the flow, plus suction in the wake behind them. A depth buffer along the flow decides which surfaces are shielded by the ones in front.",
    frictionTerm: "Skin friction",
    frictionText: "The ITTC-57 friction line, with a form factor for a streamlined body.",
    waveTerm: "Wave drag",
    waveText: "Peaks near the surface around hull speed and fades below about 0.6 m.",
    calibrationTerm: "Calibration",
    calibrationText: (newtons: string) =>
      `A tight streamline at 2 m/s lands at ${newtons} N, inside the published 50–80 N passive-drag range for elite swimmers.`,
    limitsHtml:
      "<b>Honest limits.</b> This is not CFD. Absolute numbers are estimates; comparing one pose with another is what the model is built for. The animated stroke cycles, propulsion included, are quasi-steady estimates too.",
    tech: "Written in Rust with the Bevy engine. One program, about 60 fps on integrated graphics.",
  },

  faq: {
    eyebrow: "Questions",
    title: "Quick answers.",
    /** Plain text: also published as FAQPage structured data. Numbers come formatted from Home.astro. */
    items: (n: { tight: string; headUp: string; surface: string }) => [
      {
        q: "What is Hydrodrag?",
        a: "Hydrodrag is a free desktop app that shows where a swimmer's drag comes from. You pose a 3D body in the water, set the speed and depth, and a live heatmap and a list of body parts show what creates the most resistance, in newtons and percent. It's made for swimmers, coaches and anyone curious about swimming technique.",
      },
      {
        q: "Is Hydrodrag free?",
        a: "Yes. It's free for any noncommercial use, including personal training, clubs, schools and research, with no account, ads or subscription. Commercial use, such as paid coaching or a paid product, needs permission first.",
      },
      {
        q: "Which computers does it run on?",
        a: "Windows 10 and 11 (64-bit), 64-bit Linux, and macOS 11 or later on Apple silicon and Intel Macs. There is no phone, tablet or browser version.",
      },
      {
        q: "Does it work offline, and does it collect data?",
        a: "It works offline once downloaded. There is no telemetry, and your poses and strokes are saved as files on your own computer.",
      },
      {
        q: "What slows a swimmer down the most?",
        a: `Three things add up: form drag (water pressure on the surfaces that face the flow), wave drag near the surface, and friction along the skin. Position changes them a lot. In Hydrodrag's model, at 2 m/s, lifting the head 35° in a streamline raises total drag by ${n.headUp}, and gliding at 0.15 m instead of 0.6 m deep raises it by ${n.surface}.`,
      },
      {
        q: "How accurate are the numbers?",
        a: `They are estimates from a real-time engineering model, not CFD or a lab measurement. A tight streamline at 2 m/s gives ${n.tight} N, inside the 50–80 N range published for elite swimmers. Use it to compare one position with another rather than for exact totals.`,
      },
      {
        q: "Can it show full strokes, not just a glide?",
        a: "Yes. It animates freestyle, backstroke, breaststroke, butterfly and the underwater dolphin kick, and plots drag and propulsion through the cycle. You can edit the strokes, compare two of them and share them as files.",
      },
    ],
  },

  download: {
    version: (v: string) => `Version ${v}`,
    latest: "Latest version",
    /** Live counter. `n` is already formatted, and always 100 or more. */
    count: (n: string) => `${n} downloads`,
    title: "Get Hydrodrag.",
    lede: "Free for personal, team and school use. No admin rights, no account, and it works offline.",
    /** The big button. `os` is "Windows", "Linux" or "macOS". */
    forOs: (os: string) => `Download for ${os}`,
    // What each download runs on. `all` is shown when the visitor's system isn't a desktop one.
    systems: {
      windows: "Windows 10/11, 64-bit",
      linux: "Linux, 64-bit (x86-64)",
      macos: "macOS, Apple silicon and Intel",
      all: "Windows · Linux · macOS",
    },
    // Second button, next to the main one.
    alt: {
      windows: "Portable .zip",
      linux: ".tar.gz archive",
    },
    mobileNote:
      "Hydrodrag is a desktop app. Open this page on a Windows, Linux or Mac computer to install it, or pick a file below.",
    allTitle: "All downloads",
    // Link text in the list of every download.
    formats: {
      installer: "Installer (.exe)",
      zip: "Portable (.zip)",
      appImage: "AppImage",
      tarGz: "Archive (.tar.gz)",
      dmg: "Disk image (.dmg)",
    },
    installTitle: "Install notes",
    install: {
      windows: {
        title: "Installing on Windows",
        stepsHtml: [
          "Run <code>hydrodrag-setup-windows-x64.exe</code>. It installs for your user only, so it doesn't ask for admin rights.",
          "If Windows SmartScreen says it doesn't recognise the app (it isn't code-signed yet), click <b>More info</b> then <b>Run anyway</b>.",
          "Open Hydrodrag from the Start menu, the desktop shortcut, or by searching <b>Hydrodrag</b> in Windows search.",
          "Rather not install anything? Unzip <code>hydrodrag-windows-x64.zip</code> anywhere and run <code>hydrodrag.exe</code>.",
        ],
      },
      linux: {
        title: "Installing on Linux",
        stepsHtml: [
          "Make the AppImage executable: run <code>chmod +x hydrodrag-linux-x86_64.AppImage</code>, or open the file's <b>Properties</b> and turn on <b>Allow executing file as program</b>.",
          "Double-click it, or start it from a terminal with <code>./hydrodrag-linux-x86_64.AppImage</code>. Nothing is installed: to remove Hydrodrag, delete the file.",
          "Prefer a plain archive? Unpack <code>hydrodrag-linux-x64.tar.gz</code> and run <code>hydrodrag</code> from the folder.",
        ],
      },
      macos: {
        title: "Installing on macOS",
        stepsHtml: [
          "Open <code>hydrodrag-macos-universal.dmg</code> and drag <b>Hydrodrag</b> into <b>Applications</b>. The same app runs on Apple silicon and Intel Macs.",
          "The app isn't notarized by Apple yet, so macOS blocks the first launch. Right-click (or Control-click) Hydrodrag in Applications, choose <b>Open</b>, then <b>Open</b> again.",
          "No Open button (macOS 15 and later)? Go to <b>System Settings → Privacy &amp; Security</b>, scroll down and click <b>Open Anyway</b>. After that it opens like any other app.",
        ],
      },
    },
    allReleases: "All releases →",
  },

  contact: {
    eyebrow: "Contact",
    title: "Questions, ideas, a pose that looks wrong?",
    lede: "Write to me. I'm a swimmer, so feedback from other swimmers and coaches is the most useful thing you can send.",
    email: "Email",
    at: "at",
    licenseEyebrow: "License",
    licenseHtml: (href: string) =>
      `Anyone can download Hydrodrag, use it, read the code and share it, as long as it isn't for a commercial purpose. Want to use it commercially, for example in a paid product, service or coaching program? Email me first. Read <a href="${href}">the license in plain words</a>.`,
  },

  footer: {
    tagline: "Free for noncommercial use · made by a swimmer, in Rust",
    terms: "Terms and conditions",
    license: "License",
    source: "Source on GitHub",
  },

  appShot: {
    alt: "Hydrodrag: a swimmer in tight streamline at 0.6 m depth with a drag heatmap, joint sliders on the left and a drag breakdown on the right.",
    notes: [
      {
        title: "Pose every joint",
        text: "Neck, spine, shoulders, elbows, wrists, hips, knees and ankles, all within anatomical limits. Symmetric mode mirrors left and right.",
      },
      { title: "Set the swim", text: "Speed with pace per 100 m, glide depth, pitch, roll and yaw." },
      {
        title: "Live drag heatmap",
        text: "Every patch of skin is coloured by the drag it makes. Shielded areas, like a head tucked between the arms, go cool.",
      },
      { title: "Total drag", text: "In Newtons, split into form, wave and skin friction, with the power you need to hold the pace." },
      { title: "Where it comes from", text: "Every body part ranked by its share. Hover one and it lights up in 3D." },
      { title: "Drag vs speed", text: "The curve for the current pose, from an easy glide to sprint speed." },
    ],
  },

  explorer: {
    speed: "Glide speed",
    pace: "pace",
    form: "Form",
    formText: "pressure on surfaces facing the flow",
    wave: "Wave",
    waveText: "energy lost making waves near the surface",
    friction: "Friction",
    frictionText: "water dragging along the skin",
    reference: "reference",
    // {drag}, {speed} and {watts} are filled in by the page's script.
    tooltip: "{drag} N at {speed} m/s, about {watts} W to hold it",
    foot: (height: string, mass: string) =>
      `Model output for a ${height} m, ${mass} kg swimmer, passive glide. Hover a row for the pose.`,
    tposeHtml: (ratio: string) =>
      ` A T-pose would cost <b class="hot">${ratio}×</b> a tight streamline, so it's left off the chart.`,
    // Keyed by the preset name in drag-curves.json. A missing description falls back to the JSON's English one.
    presets: {
      "Tight streamline": { name: "Tight streamline", description: "" },
      "Streamline at surface": { name: "Streamline at the surface", description: "" },
      "Streamline, head up": { name: "Streamline, head up 35°", description: "" },
      "Arms at sides": { name: "Arms at sides", description: "" },
      "Loose streamline": { name: "Loose streamline", description: "" },
      "Freestyle glide (one arm)": { name: "Freestyle glide (one arm)", description: "" },
      "Streamline, knees bent": { name: "Streamline, knees bent", description: "" },
    } as Record<string, { name: string; description: string }>,
  },

  swimmer: {
    aria: "A swimmer gliding in streamline. Flow lines part around the body; the chest and head glow hottest.",
    torso: "Torso",
    head: "Head",
  },

  legal: {
    back: "Back to Hydrodrag",
    updated: "Last updated",
    date: "20 December 2026",
    // Shown on translated legal pages only.
    translationNote: "",
  },

  notFound: {
    title: "Page not found · Hydrodrag",
    description: "This page doesn't exist on the Hydrodrag website.",
    heading: "Off the lane line.",
    text: "There's no page at this address. It may have moved, or the link may have a typo.",
  },

  terms: {
    title: "Terms and conditions · Hydrodrag",
    description:
      "The terms for using the Hydrodrag desktop app and this website, in plain words: the license, downloads, your data, model estimates, warranty and liability.",
    eyebrow: "Terms and conditions",
    heading: "The fine print, kept short.",
    lede: "These terms cover the Hydrodrag desktop app and this website. By downloading or using either one, you agree to them. If you don't, please don't use them.",
    sections: [
      {
        title: "Who makes Hydrodrag",
        html: "<p>Hydrodrag is an independent project by Luis Varela, a swimmer who writes software. It isn't a company product, and there is no paid service behind it.</p>",
      },
      {
        title: "The license",
        html: '<p>Your rights to use, copy, share and change the app come from the <a href="{license}">PolyForm Noncommercial License 1.0.0</a>. In short: any noncommercial use is free. Selling Hydrodrag, putting it in a paid product or service, or using it in paid coaching or consulting needs a separate written license from me.</p>',
      },
      {
        title: "Estimates, not advice",
        html: "<p>Hydrodrag uses a simplified real-time model. It isn't computational fluid dynamics or a lab measurement, and the absolute numbers are estimates. The model is built to compare one pose with another.</p><p>Nothing in the app or on this site is medical, coaching or safety advice. Talk to a qualified coach or doctor before you change how you train, and never practise breath-holding or long underwater glides alone.</p>",
      },
      {
        title: "Fair use of the app and the site",
        html: "<ul><li>Don't remove or change the copyright and license notices.</li><li>Don't pass off a modified version as the official Hydrodrag, or say I endorse it when I don't.</li><li>Don't use this site, or copies of the app, to spread malware or to harm other people.</li></ul>",
      },
      {
        title: "Downloads and updates",
        html: '<p>Official downloads come only from the <a href="{releases}">releases page on GitHub</a>, which the buttons on this site link to. A copy from anywhere else may have been changed.</p><p>The app isn\'t code-signed yet, so Windows and macOS may warn you before it runs. Updates aren\'t guaranteed: features can change, and the project may stop at any time.</p>',
      },
      {
        title: "Your data",
        html: "<p>The app works offline. There's no account and no telemetry, and it sends nothing over the internet. Your scenarios are saved as files on your own computer, and you decide who gets them.</p><p>This website uses no cookies and no analytics. It only remembers your language choice in your own browser. The companies that host the site and the downloads (Cloudflare and GitHub) may keep technical logs, such as IP addresses, under their own privacy policies. If you email me, I use your address only to reply.</p>",
      },
      {
        title: "No warranty",
        html: "<p>As far as the law allows, Hydrodrag and this site are provided as they are, without any warranty or guarantee of any kind, including that they are accurate, error-free or fit for a particular purpose.</p>",
      },
      {
        title: "Limitation of liability",
        html: "<p>As far as the law allows, I am not liable for any damage or loss that comes from using, or not being able to use, the app, its results or this site. Nothing in these terms limits rights that the law where you live doesn't allow to be limited.</p>",
      },
      {
        title: "Changes to these terms",
        html: "<p>I may update these terms as the project grows. The date at the top of this page shows the latest version. If you keep using Hydrodrag after a change, the new terms apply.</p>",
      },
    ],
    contactTitle: "Contact",
    contactText: "Questions about these terms? Write to me, or open an issue on GitHub.",
  },

  license: {
    title: "License · Hydrodrag",
    description:
      "Hydrodrag is free for any noncommercial use under the PolyForm Noncommercial License 1.0.0. What you can do, what needs permission, and the full license text.",
    eyebrow: "License",
    heading: "Free for noncommercial use.",
    lede: "Hydrodrag is released under the PolyForm Noncommercial License 1.0.0. Here's what that means in plain words, followed by the full legal text.",
    canTitle: "You can",
    can: [
      "Download and use it for free: alone, with your team or club, at school or for research.",
      "Read and study the source code.",
      "Share copies with other people, as long as the license and the copyright notice go with them.",
      "Change it and build on it, for noncommercial purposes.",
    ],
    needTitle: "You need permission to",
    need: [
      "Sell Hydrodrag, or a changed version of it.",
      "Bundle it in a paid product or service.",
      "Use it in paid coaching, consulting or other commercial work.",
    ],
    commercialTitle: "Commercial license",
    commercialText: "Want to use Hydrodrag commercially? Email me first and we'll work out a license.",
    noticeTitle: "Required notice",
    fullTitle: "Full license text",
    fullNote: "Reproduced from the LICENSE file in the source code.",
    disclaimer: "This summary is here to help, but it isn't legal advice and doesn't replace the license text below.",
  },
};

export type Dict = typeof en;
