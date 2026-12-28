#!/usr/bin/env python3
"""Packs the extension into build/isimud-lang.vsix, which VS Code can install."""

import json
import zipfile
from pathlib import Path
from xml.sax.saxutils import escape, quoteattr

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FILES = [
    "package.json", "package.nls.json", "package.nls.pt-br.json", "package.nls.es.json",
    "README.md", "extension.js", "compiler.js", "messages.js",
    "language-configuration.json", "syntaxes/isimud.tmLanguage.json",
    "icons/isimud.png", "icons/file-dark.svg", "icons/file-light.svg",
]
TYPES = """<?xml version="1.0" encoding="utf-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="json" ContentType="application/json"/>
<Default Extension="js" ContentType="application/javascript"/>
<Default Extension="png" ContentType="image/png"/>
<Default Extension="svg" ContentType="image/svg+xml"/>
<Default Extension="md" ContentType="text/markdown"/>
<Default Extension="txt" ContentType="text/plain"/>
<Default Extension="vsixmanifest" ContentType="text/xml"/>
</Types>
"""


def manifest(package):
    source = package["repository"]["url"]
    links = {"Source": f"{source}.git", "GitHub": f"{source}.git", "Support": package["bugs"]["url"], "Learn": package["homepage"]}
    links = "\n".join(f'<Property Id="Microsoft.VisualStudio.Services.Links.{name}" Value={quoteattr(link)}/>'
                      for name, link in links.items())
    return f"""<?xml version="1.0" encoding="utf-8"?>
<PackageManifest Version="2.0.0" xmlns="http://schemas.microsoft.com/developer/vsx-schema/2011">
<Metadata>
<Identity Language="en-US" Id={quoteattr(package["name"])} Version={quoteattr(package["version"])} Publisher={quoteattr(package["publisher"])}/>
<DisplayName>{escape(package["displayName"])}</DisplayName>
<Description xml:space="preserve">{escape(package["description"])}</Description>
<Tags>{escape(",".join(package["keywords"]))}</Tags>
<Categories>{escape(",".join(package["categories"]))}</Categories>
<GalleryFlags>Public</GalleryFlags>
<Properties>
<Property Id="Microsoft.VisualStudio.Code.Engine" Value={quoteattr(package["engines"]["vscode"])}/>
{links}
<Property Id="Microsoft.VisualStudio.Services.Branding.Color" Value={quoteattr(package["galleryBanner"]["color"])}/>
<Property Id="Microsoft.VisualStudio.Services.Branding.Theme" Value={quoteattr(package["galleryBanner"]["theme"])}/>
<Property Id="Microsoft.VisualStudio.Services.GitHubFlavoredMarkdown" Value="true"/>
<Property Id="Microsoft.VisualStudio.Services.Content.Pricing" Value="Free"/>
</Properties>
<License>extension/LICENSE-MIT.txt</License>
<Icon>extension/icons/isimud.png</Icon>
</Metadata>
<Installation><InstallationTarget Id="Microsoft.VisualStudio.Code"/></Installation>
<Dependencies/>
<Assets>
<Asset Type="Microsoft.VisualStudio.Code.Manifest" Path="extension/package.json" Addressable="true"/>
<Asset Type="Microsoft.VisualStudio.Services.Icons.Default" Path="extension/icons/isimud.png" Addressable="true"/>
<Asset Type="Microsoft.VisualStudio.Services.Content.Details" Path="extension/README.md" Addressable="true"/>
<Asset Type="Microsoft.VisualStudio.Services.Content.License" Path="extension/LICENSE-MIT.txt" Addressable="true"/>
</Assets>
</PackageManifest>
"""


def main():
    package = json.loads((HERE / "package.json").read_text(encoding="utf-8"))
    texts = json.loads((HERE / "package.nls.json").read_text(encoding="utf-8"))
    package["description"] = texts["description"]
    target = ROOT / "build" / "isimud-lang.vsix"
    target.parent.mkdir(exist_ok=True)
    with zipfile.ZipFile(target, "w", zipfile.ZIP_DEFLATED) as archive:
        archive.writestr("[Content_Types].xml", TYPES)
        archive.writestr("extension.vsixmanifest", manifest(package))
        for name in FILES:
            archive.write(HERE / name, f"extension/{name}")
        for name in ["LICENSE-MIT", "LICENSE-APACHE"]:
            archive.write(ROOT / name, f"extension/{name}.txt")
    print(f"Built {target.relative_to(ROOT)}")


main()
