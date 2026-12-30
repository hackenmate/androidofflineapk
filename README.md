# AndroidLink Offline

Aplicación de escritorio Windows x64 para visualizar y controlar un Android autorizado por USB. La pantalla se abre en una ventana independiente de scrcpy.

## Instalación
En Actions, abre una compilación exitosa y descarga AndroidLink-Offline-Windows-x64 en Artifacts. Extrae el ZIP y ejecuta el instalador NSIS. El instalador no tiene firma digital. Autoriza la depuración USB solo en tu propia computadora.

## Compilación
En Windows con Node 24, Rust MSVC y C++ Build Tools, ejecuta `npm ci`, luego `./scripts/Motor.ps1` desde PowerShell y `npm run tauri build -- --bundles nsis`. Durante la compilación se descarga scrcpy 5.2 de Genymobile y se verifica el SHA-256. El instalador incorpora el motor y WebView2 para uso sin conexión. La prueba física USB queda pendiente.


## AndroidLink 2.0 · Fase 1
En Windows x64, conecta tu Android personal, autoriza la depuración USB en tu PC de confianza y pulsa Actualizar en Conexión. Selecciona un dispositivo USB autorizado. En Biblioteca USB busca el identificador de una aplicación de usuario del perfil principal. Puedes guardar la aplicación, partidas o ambas. Para Minecraft busca com.mojang.minecraftpe. Mantén el programa abierto y el teléfono conectado hasta ver el resultado. Cierra el juego antes de copiar para evitar cambios durante la lectura.

Se crea una carpeta por operación en %LOCALAPPDATA%\\com.androidlink.offline\\Biblioteca, con inventario.txt. Si falla una transferencia se intenta eliminar el directorio temporal .partial-. Tras un cierre inesperado, no uses carpetas .partial-. Comprueba el inventario antes de borrar datos originales. Las copias locales no están cifradas por la aplicación.

Se leen base.apk y APK divididos de /data/app, mundos externos en Android/data/com.mojang.minecraftpe/files/games/com.mojang/minecraftWorlds o games/com.mojang/minecraftWorlds, y carpetas saves, Saves o Saved/SaveGames en Android/data/<paquete>/files para otros juegos. El acceso depende del dispositivo. No se copian datos internos privados, licencias, OBB, cuentas ni partidas en servidores. No se instala ni ejecuta el respaldo en Windows.

El perfil de video se estima al iniciar con RAM, hilos, adaptador de video y pantalla detectados por Windows. El valor es un límite de transmisión, no una medición de rendimiento. Los ajustes manuales prevalecen. Usa Aplicar recomendación para recuperar el ajuste automático tras cambiar de perfil. Los datos de hardware permanecen en la PC.
