# AndroidLink Offline

Aplicación de escritorio Windows x64 para visualizar y controlar un Android autorizado por USB. La pantalla se abre en una ventana independiente de scrcpy.

## Instalación
En Actions, abre una compilación exitosa y descarga AndroidLink-Offline-Windows-x64 en Artifacts. Extrae el ZIP y ejecuta el instalador NSIS. El instalador no tiene firma digital. Autoriza la depuración USB solo en tu propia computadora.

## Compilación
En Windows con Node 24, Rust MSVC y C++ Build Tools, ejecuta `npm ci`, luego `./scripts/Motor.ps1` desde PowerShell y `npm run tauri build -- --bundles nsis`. Durante la compilación se descarga scrcpy 5.2 de Genymobile y se verifica el SHA-256. El instalador incorpora el motor y WebView2 para uso sin conexión. La prueba física USB queda pendiente.


## AndroidLink 2.0 · Fase 1
En Windows x64, conecta tu Android personal, autoriza la depuración USB en tu PC de confianza y pulsa Actualizar en Conexión. Selecciona un dispositivo USB autorizado. En Biblioteca USB busca el identificador de una aplicación de usuario del perfil principal. Puedes guardar la aplicación, partidas o ambas. Para Minecraft busca com.mojang.minecraftpe. Mantén el programa abierto y el teléfono conectado hasta ver el resultado. Cierra el juego antes de copiar para evitar cambios durante la lectura.

Se crea una carpeta por operación en %LOCALAPPDATA%\\com.androidlink.offline\\Biblioteca, con inventario.txt. Si falla una transferencia se intenta eliminar el directorio temporal .partial-. Tras un cierre inesperado, no uses carpetas .partial-. Comprueba el inventario antes de borrar datos originales. Las copias locales no están cifradas por la aplicación.

Se leen base.apk y APK divididos de /data/app, mundos externos en Android/data/com.mojang.minecraftpe/files/games/com.mojang/minecraftWorlds o games/com.mojang/minecraftWorlds, y carpetas saves, Saves o Saved/SaveGames en Android/data/<paquete>/files para otros juegos. El acceso depende del dispositivo. No se copian datos internos privados, licencias, OBB, cuentas ni partidas en servidores. La biblioteca guarda copias. Android virtual permite ejecutar las compatibles.

El perfil de video se estima al iniciar con RAM, hilos, adaptador de video y pantalla detectados por Windows. El valor es un límite de transmisión, no una medición de rendimiento. Los ajustes manuales prevalecen. Usa Aplicar recomendación para recuperar el ajuste automático tras cambiar de perfil. Los datos de hardware permanecen en la PC.

## Fase 2 · Android virtual opcional (Windows x64)
La duplicación y las copias USB funcionan sin este complemento. AndroidLink inicia el Android Emulator oficial instalado por el usuario. No redistribuye imágenes de Android. Configura Android Studio desde https://developer.android.com/studio, SDK Manager → SDK Tools → Android Emulator y Platform-Tools. Usa la ubicación estándar de Windows o define ANDROID_HOME y reinicia AndroidLink. Habilita la virtualización y la plataforma de hipervisor de Windows si la PC lo requiere. En Device Manager crea un AVD dedicado x86_64, por ejemplo Android 14 API 34. Se requiere Internet para preparar el SDK y descargar la imagen.

1. Con el teléfono desconectado entra a Android virtual, pulsa Actualizar y selecciona el AVD.
2. Inicia Android. Al arrancar desde AndroidLink se solicitan 2, 3 o 4 GB de RAM según la PC y GPU automática. Si ya está funcionando se conserva su configuración.
3. Elige la copia por fecha y pulsa Instalar o jugar. Se instalan el APK base y sus componentes juntos si falta el paquete. No se sustituye una instalación existente. El juego aparece en la ventana del emulador. Ciérrala para apagar el dispositivo virtual.
4. Para copiar partidas cierra el juego con Forzar detención en Ajustes del AVD. La restauración solo crea carpetas ausentes. Se omiten las existentes para evitar pérdida de progreso. Si una transferencia falla, puede quedar una carpeta .androidlink-partial. El juego podría no reconocer los archivos o usar otra ubicación. No borres el respaldo original.

Usa copias propias y de confianza. Un APK ARM puede ser incompatible con x86_64. No se descargan componentes adicionales del juego ni se transfieren licencias. Ciertos juegos dependen de servidores, Google Play, controles de integridad o dispositivos físicos. Los controles de scrcpy son para duplicación. El AVD usa los controles propios del emulador.

Pruebas de integración en GitHub Actions con un APK de prueba original (Pulso). El script tests/virtual/run.sh se debe ejecutar solo dentro del emulador desechable de CI, donde instala y quita el paquete de prueba.
