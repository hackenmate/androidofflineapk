set -eu
cd tests/virtual
B="$ANDROID_HOME/build-tools/34.0.0"
J="$ANDROID_HOME/platforms/android-34/android.jar"
mkdir -p classes dex
javac -source 8 -target 8 -cp "$J" -d classes Main.java
"$B/d8" --lib "$J" --min-api 26 --output dex classes/pe/androidlink/taptest/*.class
"$B/aapt" package -f -M AndroidManifest.xml -I "$J" -F raw.apk
(cd dex && zip -q ../raw.apk classes.dex)
"$B/zipalign" -f 4 raw.apk aligned.apk
keytool -genkeypair -keystore test.jks -keyalg RSA -alias test -storepass testpass -keypass testpass -dname CN=Test
"$B/apksigner" sign --ks test.jks --ks-pass pass:testpass --out tap.apk aligned.apk
rustc --edition 2024 probe.rs -o probe
./probe
