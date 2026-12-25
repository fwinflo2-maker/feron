// Construit le paquet installable feron-VERSION.vsix, sans dépendance.
// Le même contenu donne toujours le même fichier, octet pour octet.
import { readFileSync, writeFileSync } from "node:fs";
import { crc32, deflateRawSync } from "node:zlib";

const ici = new URL("./", import.meta.url);
const lire = (nom) => readFileSync(new URL(nom, ici));
const p = JSON.parse(lire("package.json"));
const xml = (t) => String(t).replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);

const depot = p.repository.url;
const mots = [...p.keywords, "debuggers", ...p.contributes.languages.flatMap((l) => l.extensions.map((e) => `__ext_${e.slice(1)}`))];
const liens = { Source: depot, Getstarted: depot, GitHub: depot, Support: p.bugs.url, Learn: p.homepage };

const manifeste = `<?xml version="1.0" encoding="utf-8"?>
<PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011">
  <Metadata>
    <Identity Language="en-US" Id="${xml(p.name)}" Version="${xml(p.version)}" Publisher="${xml(p.publisher)}"/>
    <DisplayName>${xml(p.displayName)}</DisplayName>
    <Description xml:space="preserve">${xml(p.description)}</Description>
    <Tags>${xml(mots.join(","))}</Tags>
    <Categories>${xml(p.categories.join(","))}</Categories>
    <GalleryFlags>${p.preview ? "Public Preview" : "Public"}</GalleryFlags>
    <Properties>
      <Property Id="Microsoft.VisualStudio.Code.Engine" Value="${xml(p.engines.vscode)}"/>
      <Property Id="Microsoft.VisualStudio.Code.ExtensionKind" Value="workspace"/>
      <Property Id="Microsoft.VisualStudio.Code.ExecutesCode" Value="true"/>
${Object.entries(liens)
  .map(([nom, url]) => `      <Property Id="Microsoft.VisualStudio.Services.Links.${nom}" Value="${xml(url)}"/>`)
  .join("\n")}
      <Property Id="Microsoft.VisualStudio.Services.Branding.Color" Value="${xml(p.galleryBanner.color)}"/>
      <Property Id="Microsoft.VisualStudio.Services.Branding.Theme" Value="${xml(p.galleryBanner.theme)}"/>
      <Property Id="Microsoft.VisualStudio.Services.GitHubFlavoredMarkdown" Value="true"/>
      <Property Id="Microsoft.VisualStudio.Services.Content.Pricing" Value="Free"/>
    </Properties>
    <License>extension/LICENSE.txt</License>
    <Icon>extension/${xml(p.icon)}</Icon>
  </Metadata>
  <Installation><InstallationTarget Id="Microsoft.VisualStudio.Code"/></Installation>
  <Dependencies/>
  <Assets>
    <Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true"/>
    <Asset Type="Microsoft.VisualStudio.Services.Content.Details" Path="extension/README.md" Addressable="true"/>
    <Asset Type="Microsoft.VisualStudio.Services.Content.Changelog" Path="extension/CHANGELOG.md" Addressable="true"/>
    <Asset Type="Microsoft.VisualStudio.Services.Content.License" Path="extension/LICENSE.txt" Addressable="true"/>
    <Asset Type="Microsoft.VisualStudio.Services.Icons.Default" Path="extension/${xml(p.icon)}" Addressable="true"/>
  </Assets>
</PackageManifest>
`;
const types = `<?xml version="1.0" encoding="utf-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension=".json" ContentType="application/json"/><Default Extension=".js" ContentType="application/javascript"/><Default Extension=".md" ContentType="text/markdown"/><Default Extension=".vsixmanifest" ContentType="text/xml"/><Default Extension=".txt" ContentType="text/plain"/><Default Extension=".png" ContentType="image/png"/></Types>
`;

const contenu = [
  ["extension.vsixmanifest", Buffer.from(manifeste)],
  ["[Content_Types].xml", Buffer.from(types)],
  ...[
    "package.json",
    "extension.js",
    "protocole.js",
    "language-configuration.json",
    "syntaxes/feron.tmLanguage.json",
    "README.md",
    "CHANGELOG.md",
    p.icon,
  ].map((nom) => [`extension/${nom}`, lire(nom)]),
  ["extension/LICENSE.txt", lire("../../LICENSE")],
];

const morceaux = [];
const table = [];
let position = 0;
for (const [nom, brut] of contenu) {
  // Fins de ligne identiques sur tous les systèmes.
  const texte = !nom.endsWith(".png");
  const octets = texte ? Buffer.from(brut.toString("utf8").replaceAll("\r\n", "\n")) : brut;
  const serre = deflateRawSync(octets, { level: 9 });
  const chemin = Buffer.from(nom);
  const commun = Buffer.alloc(26);
  commun.writeUInt16LE(20, 0); // version
  commun.writeUInt16LE(0x800, 2); // noms en UTF-8
  commun.writeUInt16LE(8, 4); // deflate
  commun.writeUInt16LE(0, 6);
  commun.writeUInt16LE(0x21, 8); // 1er janvier 1980
  commun.writeUInt32LE(crc32(octets), 10);
  commun.writeUInt32LE(serre.length, 14);
  commun.writeUInt32LE(octets.length, 18);
  commun.writeUInt16LE(chemin.length, 22);
  morceaux.push(Buffer.from("PK\x03\x04", "latin1"), commun, chemin, serre);
  const fin = Buffer.alloc(14);
  fin.writeUInt32LE(position, 10);
  table.push(Buffer.from("PK\x01\x02\x14\x00", "latin1"), commun, fin, chemin);
  position += 30 + chemin.length + serre.length;
}
const index = Buffer.concat(table);
const fin = Buffer.alloc(22);
fin.write("PK\x05\x06", "latin1");
fin.writeUInt16LE(contenu.length, 8);
fin.writeUInt16LE(contenu.length, 10);
fin.writeUInt32LE(index.length, 12);
fin.writeUInt32LE(position, 16);

const sortie = `${p.name}-${p.version}.vsix`;
writeFileSync(new URL(sortie, ici), Buffer.concat([...morceaux, index, fin]));
console.log(`${sortie} : ${contenu.length} fichiers`);
