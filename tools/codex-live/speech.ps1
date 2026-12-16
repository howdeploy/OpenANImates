$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Speech
$text = [Text.Encoding]::UTF8.GetString([Convert]::FromBase64String([Console]::In.ReadToEnd()))
$voice = [System.Speech.Synthesis.SpeechSynthesizer]::new()
$stream = [IO.MemoryStream]::new()
try {
    $ru = $voice.GetInstalledVoices() | Where-Object { $_.Enabled -and $_.VoiceInfo.Culture.Name -eq 'ru-RU' } | Select-Object -First 1
    if ($ru) { $voice.SelectVoice($ru.VoiceInfo.Name) }
    $voice.SetOutputToWaveStream($stream)
    $voice.Speak($text)
    $voice.SetOutputToNull()
    $stream.WriteTo([Console]::OpenStandardOutput())
} finally {
    $voice.Dispose()
    $stream.Dispose()
}
