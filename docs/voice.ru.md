# Голос, липсинк и разговор без кнопки

## Озвучка (TTS) и распознавание речи (STT)

Настраивается в **Настройки → Голос**:
- **Локальные сервисы на этом компьютере** — кнопка **Найти локальные** автоматически обнаруживает запущенные на Linux, Windows или macOS OpenAI-совместимые STT/TTS-серверы (Whisper, Faster-Whisper, whisper.cpp, Speaches, Kokoro-FastAPI, OpenedAI-Speech, Silero/GigaAM-бриджи и др.) и подставляет их URL, модель и голос в один клик.
- **Свой HTTP(S)** — любой локальный, LAN (`192.168.x.x` / `10.x.x.x` / `.local`) или удалённый HTTPS OpenAI-совместимый API: `/v1/audio/transcriptions` (STT) и `/v1/audio/speech` (TTS, `response_format: wav`).

### Использование из CLI

```sh
export OPENANIMATES_STT_URL=http://127.0.0.1:8080/v1/audio/transcriptions
export OPENANIMATES_STT_MODEL=whisper-1
export OPENANIMATES_TTS_URL=http://127.0.0.1:8080/v1/audio/speech
export OPENANIMATES_TTS_MODEL=tts-1
export OPENANIMATES_TTS_VOICE=alloy

cargo run --locked -- transcribe recording.wav
cargo run --locked -- synthesize reply.wav 'Привет!'
```

Опциональные ключи: `OPENANIMATES_STT_KEY`, `OPENANIMATES_TTS_KEY`. Слова-подсказки: `OPENANIMATES_STT_PROMPT`.

## Горячие клавиши и потоковый вывод

- **Правый Alt:** короткое нажатие открывает ввод текста по центру экрана; повторное — отправляет; удержание от 200 мс записывает голос.
- **F9:** запись голоса при активном окне.
- Предложения отправляются в TTS по мере генерации ответа с предзагрузкой следующего WAV; новое сообщение или нажатие микрофона мгновенно прерывает воспроизведение.

## Формантный липсинк

Речь в Desktop и видеокружках Telegram анализируется окнами по 20 мс, приводя в движение 5 гласных морфов (`aa`, `ih`, `ou`, `ee`, `oh`, VRM-биндинги или `jawOpen`/`jaw`) и лёгкие движения головы/груди.

## Разговор без кнопки (Hands-Free Duplex)

Включается переключателем **Разговор без кнопки**. Пайплайн подмешивает цифровой эталон речи и музыки из CPAL, прогоняет через оценку эха + [Sonora](https://github.com/dignifiedquire/sonora) WebRTC AEC3 и [Earshot](https://github.com/pykeio/earshot) VAD (блоки 10 мс @ 16 кГц). Речь пользователя автоматически перебивает текущий ответ.

Проверка DSP на записанных WAV:

```sh
cargo run --release --locked --features duplex -- probe-duplex far.wav microphone.wav
```
