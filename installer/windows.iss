#ifndef AppVersion
  #error Pass /DAppVersion=<version> to ISCC
#endif

[Setup]
AppId=DvShu.ImageViewer
AppName=Image Viewer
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

[Files]
Source: "..\target\x86_64-pc-windows-msvc\release\image-viewer.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Image Viewer"; Filename: "{app}\image-viewer.exe"
Name: "{userdesktop}\Image Viewer"; Filename: "{app}\image-viewer.exe"; Tasks: desktopicon

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; Flags: unchecked

[Registry]
; Register only an Open With candidate. Do not change the user's default app.
Root: HKCU; Subkey: "Software\Classes\DvShu.ImageViewer.Image"; ValueType: string; ValueData: "Image Viewer image"; Flags: uninsdeletekey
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
