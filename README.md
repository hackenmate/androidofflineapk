# AndroidLink Offline

Aplicación de escritorio Windows x64 para visualizar y controlar un Android autorizado por USB. La pantalla se abre en una ventana independiente de scrcpy.

## Instalación
En Actions, abre una compilación exitosa y descarga AndroidLink-Offline-Windows-x64 en Artifacts. Extrae el ZIP y ejecuta el instalador NSIS. El instalador no tiene firma digital. Autoriza la depuración USB solo en tu propia computadora.

## Compilación
En Windows con Node 24, Rust MSVC y C++ Build Tools, ejecuta `npm ci`, luego `./scripts/Motor.ps1` desde PowerShell y `npm run tauri build -- --bundles nsis`. Durante la compilación se descarga scrcpy 5.2 de Genymobile y se verifica el SHA-256. El instalador incorpora el motor y WebView2 para uso sin conexión. La prueba física USB queda pendiente.
