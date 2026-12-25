$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
$version = $env:VERSION
$msi = "$PWD\target\downloads\bl-studio-$version-windows-x86_64.msi"
New-Item -ItemType Directory -Force target\downloads | Out-Null
(Get-Content deploy\THIRD-PARTY-NOTICES -Raw).Replace('VERSION', $version) | Set-Content target\THIRD-PARTY-NOTICES
# MSI compares three integer fields. Reserve 100 slots each for alpha, beta and rc.
$sem = [semver]$version
$build = 301 * $sem.Patch + 300
if ($sem.PreReleaseLabel) {
    $channel, $n = $sem.PreReleaseLabel.Split('.')
    if ([int]$n -ge 100) { throw "MSI prerelease counter exceeds 99" }
    $build = 301 * $sem.Patch + @{alpha=0; beta=100; rc=200}[$channel] + [int]$n
}
$productVersion = "$($sem.Major).$($sem.Minor).$build"
function Invoke-StudioSigning($file) {
    if (!$env:WINDOWS_CERTIFICATE_BASE64) { return }
    $tool = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin\*\x64\signtool.exe' | Sort-Object FullName -Descending | Select-Object -First 1
    $cert = Join-Path $env:RUNNER_TEMP 'signing.pfx'
    try {
        [IO.File]::WriteAllBytes($cert, [Convert]::FromBase64String($env:WINDOWS_CERTIFICATE_BASE64))
        & $tool.FullName sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 /f $cert /p $env:WINDOWS_CERTIFICATE_PASSWORD $file
        & $tool.FullName verify /pa $file
    } finally {
        Remove-Item $cert -ErrorAction SilentlyContinue
    }
}
Invoke-StudioSigning target\release\bl-studio.exe
& "$env:WIX\bin\candle.exe" "-dVersion=$productVersion" -out target\studio.wixobj deploy\windows.wxs
& "$env:WIX\bin\light.exe" -spdb -out $msi target\studio.wixobj
Invoke-StudioSigning $msi
$target = "$PWD\target\extracted"
$process = Start-Process msiexec.exe -ArgumentList "/a `"$msi`" /qn TARGETDIR=`"$target`"" -Wait -PassThru
if ($process.ExitCode) { throw "MSI extraction failed with $($process.ExitCode)" }
$exe = Get-ChildItem $target -Filter bl-studio.exe -Recurse | Select-Object -First 1
python -c 'import sys,subprocess; assert subprocess.check_output([sys.argv[1],"--version"],text=True).strip()=="bl-studio "+sys.argv[2]' $exe.FullName $version
