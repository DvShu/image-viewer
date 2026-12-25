#ifndef AppVersion
  #error Pass /DAppVersion=<version> to ISCC
#endif

[Setup]
AppId=DvShu.ImageViewer
AppName={cm:ImageViewerName}
UninstallDisplayName={cm:ImageViewerName}
VersionInfoProductName=Image Viewer
VersionInfoDescription=Image Viewer Setup
AppPublisher=DvShu
AppVersion={#AppVersion}
AppPublisherURL=https://github.com/DvShu/image-viewer
DefaultDirName={localappdata}\Programs\Image Viewer
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
DisableProgramGroupPage=yes
UninstallDisplayIcon={app}\image-viewer.exe
SetupIconFile=..\assets\logo.ico
OutputDir=..\dist
OutputBaseFilename=image-viewer-v{#AppVersion}-windows-x64-setup
Compression=lzma2
SolidCompression=yes
ChangesAssociations=yes
LanguageDetectionMethod=uilanguage
ShowLanguageDialog=no
UsePreviousLanguage=no

[Languages]
; Inno Setup falls back to the first language for unmatched Windows UI languages.
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "chinesesimplified"; MessagesFile: "languages\ChineseSimplified.isl"
Name: "chinesetraditional"; MessagesFile: "languages\ChineseTraditional.isl"

[CustomMessages]
english.ImageViewerName=Image Viewer
chinesesimplified.ImageViewerName=图片查看器
chinesetraditional.ImageViewerName=圖片檢視器
english.ImageViewerDescription=View local images
chinesesimplified.ImageViewerDescription=查看本地图片
chinesetraditional.ImageViewerDescription=檢視本機圖片

[Files]
Source: "..\target\x86_64-pc-windows-msvc\release\image-viewer.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\licenses\*.txt"; DestDir: "{app}\licenses"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\{cm:ImageViewerName}"; Filename: "{app}\image-viewer.exe"
Name: "{userdesktop}\{cm:ImageViewerName}"; Filename: "{app}\image-viewer.exe"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked

[Run]
Filename: "{app}\image-viewer.exe"; Description: "{cm:LaunchProgram,{cm:ImageViewerName}}"; Flags: postinstall nowait skipifsilent

[Registry]
; Advertise supported types without changing the user's default app.
Root: HKCU; Subkey: "Software\Classes\Applications\image-viewer.exe"; ValueType: string; ValueName: "FriendlyAppName"; ValueData: "{cm:ImageViewerName}"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "DvShu.ImageViewer"; ValueData: "Software\DvShu\ImageViewer\Capabilities"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\DvShu\ImageViewer\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "{cm:ImageViewerName}"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\DvShu\ImageViewer\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "{cm:ImageViewerDescription}"
Root: HKCU; Subkey: "Software\DvShu\ImageViewer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".png"; ValueData: "DvShu.ImageViewer.Image"
Root: HKCU; Subkey: "Software\DvShu\ImageViewer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".jpg"; ValueData: "DvShu.ImageViewer.Image"
Root: HKCU; Subkey: "Software\DvShu\ImageViewer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".jpeg"; ValueData: "DvShu.ImageViewer.Image"
Root: HKCU; Subkey: "Software\DvShu\ImageViewer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".webp"; ValueData: "DvShu.ImageViewer.Image"
Root: HKCU; Subkey: "Software\DvShu\ImageViewer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".gif"; ValueData: "DvShu.ImageViewer.Image"
Root: HKCU; Subkey: "Software\DvShu\ImageViewer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".bmp"; ValueData: "DvShu.ImageViewer.Image"
Root: HKCU; Subkey: "Software\DvShu\ImageViewer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".tif"; ValueData: "DvShu.ImageViewer.Image"
Root: HKCU; Subkey: "Software\DvShu\ImageViewer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".tiff"; ValueData: "DvShu.ImageViewer.Image"
Root: HKCU; Subkey: "Software\DvShu\ImageViewer\Capabilities\FileAssociations"; ValueType: string; ValueName: ".ico"; ValueData: "DvShu.ImageViewer.Image"
Root: HKCU; Subkey: "Software\Classes\DvShu.ImageViewer.Image"; ValueType: string; ValueData: "{cm:ImageViewerName}"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\DvShu.ImageViewer.Image\DefaultIcon"; ValueType: string; ValueData: "{app}\image-viewer.exe,0"
Root: HKCU; Subkey: "Software\Classes\DvShu.ImageViewer.Image\shell\open\command"; ValueType: string; ValueData: """{app}\image-viewer.exe"" ""%1"""
Root: HKCU; Subkey: "Software\Classes\.png\OpenWithProgids"; ValueType: none; ValueName: "DvShu.ImageViewer.Image"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.jpg\OpenWithProgids"; ValueType: none; ValueName: "DvShu.ImageViewer.Image"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.jpeg\OpenWithProgids"; ValueType: none; ValueName: "DvShu.ImageViewer.Image"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.webp\OpenWithProgids"; ValueType: none; ValueName: "DvShu.ImageViewer.Image"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.gif\OpenWithProgids"; ValueType: none; ValueName: "DvShu.ImageViewer.Image"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.bmp\OpenWithProgids"; ValueType: none; ValueName: "DvShu.ImageViewer.Image"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.tif\OpenWithProgids"; ValueType: none; ValueName: "DvShu.ImageViewer.Image"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.tiff\OpenWithProgids"; ValueType: none; ValueName: "DvShu.ImageViewer.Image"; Flags: uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.ico\OpenWithProgids"; ValueType: none; ValueName: "DvShu.ImageViewer.Image"; Flags: uninsdeletevalue
