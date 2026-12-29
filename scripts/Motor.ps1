$ErrorActionPreference = 'Stop'
$dir = Join-Path $PSScriptRoot '../src-tauri/resources/engine'
$temp = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid().ToString()))
try {
  $zip = Join-Path $temp.FullName 'motor.zip'
  Invoke-WebRequest 'https://github.com/Genymobile/scrcpy/releases/download/v5.2/scrcpy-win64-v5.2.zip' -OutFile $zip
  if ((Get-FileHash $zip -Algorithm SHA256).Hash -ne 'f5f70ed1f7fa09577f1b6d79743623bfd52f325c5e4d3c37eec6771d8234e0fa') { throw 'SHA256 incorrecto' }
  Expand-Archive $zip -DestinationPath $temp.FullName
  New-Item -ItemType Directory -Force -Path $dir | Out-Null
  Get-ChildItem (Join-Path $temp.FullName 'scrcpy-win64-v5.2') -File | Where-Object { $_.Extension -notin '.vbs','.bat' } | Copy-Item -Destination $dir -Force
  foreach ($name in 'scrcpy.exe','adb.exe','scrcpy-server') { if (!(Test-Path (Join-Path $dir $name))) { throw $name } }
  & (Join-Path $dir 'adb.exe') version
  if ($LASTEXITCODE) { throw 'ADB' }
  & (Join-Path $dir 'scrcpy.exe') --version
  if ($LASTEXITCODE) { throw 'scrcpy' }
} finally { Remove-Item -LiteralPath $temp.FullName -Recurse -Force }
