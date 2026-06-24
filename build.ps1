$vsPath = "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Tools\MSVC\*\bin\Hostx64\x64"
$env:Path = "$vsPath;$env:USERPROFILE\.cargo\bin;$env:Path"
$env:TAURI_SIGNING_PRIVATE_KEY_PATH = "src-tauri\qcth.key"
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD = "qcth2026key"
npm run tauri build