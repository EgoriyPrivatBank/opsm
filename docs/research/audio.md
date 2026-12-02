# Rust audio stack для локального музыкального плеера (Windows + Linux)

Исследование проверено по живой документации на 2026-12-03. Версии: `rodio` 0.23.0,
`symphonia` 0.6.1, `cpal` 0.18.2 (транзитивно через rodio), `ogg` 0.9.2, `opus` 0.4.0.
Каждое утверждение ниже снабжено ссылкой на страницу, с которой оно снято.

---

## 0. Главный вывод (сначала про противоречие в постановке задачи)

**`rodio` 0.23.0 зависит от `symphonia` ^0.5.5, а не от 0.6.1.**

Это видно в списке фич rodio: каждая `symphonia-*` фича разворачивается в
`symphonia ^0.5.5/...` ([docs.rs/crate/rodio/0.23.0/features](https://docs.rs/crate/rodio/0.23.0/features)),
и в blanket-impl-ах на страницах rodio фигурирует `symphonia_core 0.5.5`
([docs.rs/rodio/0.23.0/rodio/struct.Player.html](https://docs.rs/rodio/0.23.0/rodio/struct.Player.html),
секция Blanket Implementations → `IntoSample`).

Практические следствия:

1. Если добавить в `Cargo.toml` и `rodio 0.23`, и `symphonia 0.6.1` напрямую, Cargo
   поставит **две** копии symphonia (0.5.5 и 0.6.1) — это разрешено, но `rodio::Decoder`
   всё равно будет декодировать через 0.5.5. Типы `symphonia::core::*` из 0.6.1
   **несовместимы** с тем, что ожидает rodio.
2. Собственный декодер-обёртка (свой `Source`, внутри symphonia 0.6.1) — рабочий путь,
   но тогда это отдельный конвейер, не связанный с `rodio::Decoder`.
3. **Opus не поддерживается ни rodio 0.23, ни symphonia 0.6.1.** Подробности в п. 6 —
   это ключевое архитектурное решение всего проекта.

---

## 1. `rodio` 0.23: устройство вывода, перечисление, выбор по имени, смена на ходу

### 1.1 Открыть дефолтное устройство

Сигнатура (проверено):
[`DeviceSinkBuilder::open_default_sink()`](https://docs.rs/rodio/0.23.0/rodio/stream/struct.DeviceSinkBuilder.html)

```rust
pub fn open_default_sink() -> Result<MixerDeviceSink, DeviceSinkError>
```

Дословно из доков: «Try to open a new OS-Sink for the default output device with its
default configuration. Failing that attempt to open OS-Sink with alternative configuration
and/or non default output devices.» То есть это не «просто дефолт», а дефолт с фолбэками.

Остальные конструкторы билдера:

```rust
pub fn from_device(device: Device) -> Result<DeviceSinkBuilder, DeviceSinkError>
pub fn from_default_device() -> Result<DeviceSinkBuilder, DeviceSinkError>
```

Методы конфигурации и открытия:

```rust
pub fn with_device(self, device: Device) -> DeviceSinkBuilder<E>
pub fn with_channels(self, channel_count: ChannelCount) -> DeviceSinkBuilder<E>
pub fn with_sample_rate(self, sample_rate: SampleRate) -> DeviceSinkBuilder<E>
pub fn with_sample_format(self, sample_format: SampleFormat) -> DeviceSinkBuilder<E>
pub fn with_buffer_size(self, buffer_size: BufferSize) -> DeviceSinkBuilder<E>
pub fn with_supported_config(self, config: &SupportedStreamConfig) -> DeviceSinkBuilder<E>
pub fn with_config(self, config: &StreamConfig) -> DeviceSinkBuilder<E>
pub fn with_error_callback<F>(self, callback: F) -> DeviceSinkBuilder<F>
pub fn open_stream(self) -> Result<MixerDeviceSink, DeviceSinkError>
pub fn open_sink_or_fallback(&self) -> Result<MixerDeviceSink, DeviceSinkError>
```

Важно: `DeviceSinkBuilder` типизирован по колбэку ошибок —
`DeviceSinkBuilder<E = fn(Error)> where E: FnMut(Error) + Send + 'static`.

Базовый работающий пример (из корневой документации крейта,
[docs.rs/rodio/0.23.0/rodio/](https://docs.rs/rodio/0.23.0/rodio/)):

```rust
use rodio::{Decoder, MixerDeviceSink};
use std::fs::File;

let handle = rodio::DeviceSinkBuilder::open_default_sink()
    .expect("open default audio stream");
let player = rodio::Player::connect_new(&handle.mixer());

let file = File::open("track.flac").unwrap();
let source = Decoder::try_from(file).unwrap();
handle.mixer().add(source);
```

### 1.2 `MixerDeviceSink` и `mixer()`

`MixerDeviceSink` — «`cpal::Stream` container. Use `mixer()` method to control output.»
([rodio::stream](https://docs.rs/rodio/0.23.0/rodio/stream/index.html)).

Ключевое правило жизни: **«When the DeviceSink is dropped playback will end»**, и в
документации `Player` — «Note that playback through Player will end if the associated
DeviceSink is dropped.» Значит дескриптор тональника должен жить столько же, сколько
плеер; хранить его в состоянии приложения, а не в локальной переменной функции.

`handle.mixer()` возвращает `Mixer` (или `&Mixer` — в примерах используется и так, и так:
`Player::connect_new(&handle.mixer())` и `handle.mixer().add(source)`).

### 1.3 Перечисление устройств и выбор по имени

В самом rodio 0.23 **нет** функции вида `rodio::devices()`. Модуль `stream` содержит только
`play`, `supported_output_configs`, `DeviceSinkBuilder`, `DeviceSinkConfig`,
`MixerDeviceSink`, `DeviceSinkError`, `PlayError`
([rodio::stream](https://docs.rs/rodio/0.23.0/rodio/stream/index.html)).

Перечисление идёт через реэкспорт cpal — `pub use cpal;` в корне rodio
([docs.rs/rodio/0.23.0/rodio/](https://docs.rs/rodio/0.23.0/rodio/), секция Re-exports).
Проверенная сигнатура cpal 0.18.2
([cpal::traits::HostTrait](https://docs.rs/cpal/0.18.2/cpal/traits/trait.HostTrait.html)):

```rust
pub trait HostTrait {
    type Devices: Iterator<Item = Self::Device>;
    type Device: DeviceTrait;

    fn is_available() -> bool;
    fn devices(&self) -> Result<Self::Devices, Error>;
    fn default_input_device(&self) -> Option<Self::Device>;
    fn default_output_device(&self) -> Option<Self::Device>;

    // provided
    fn device_by_id(&self, id: &DeviceId) -> Option<Self::Device>;
    fn input_devices(&self) -> Result<InputDevices<Self::Devices>, Error>;
    fn output_devices(&self) -> Result<OutputDevices<Self::Devices>, Error>;
}
```

Отсюда — выбор устройства по имени:

```rust
use rodio::cpal;
use rodio::cpal::traits::HostTrait;

let host = cpal::default_host();
let device = host
    .output_devices()?
    .find(|d| /* DeviceTrait::name() */ true)
    .ok_or("device not found")?;

let sink = rodio::DeviceSinkBuilder::from_device(device)?
    .open_stream()?;   // или .open_sink_or_fallback()
```

> ⚠️ Проверено: `output_devices()` существует и возвращает
> `Result<OutputDevices<...>, Error>`. Имя устройства берётся из `cpal::traits::DeviceTrait`;
> **конкретную сигнатуру `DeviceTrait::name()` в этой сессии я не открывал** — см.
> «Открытые вопросы». rodio реэкспортирует трейт как `rodio::DeviceTrait`
> ([docs.rs/rodio/0.23.0/rodio/](https://docs.rs/rodio/0.23.0/rodio/), секция Traits),
> так что импортировать cpal-трейты отдельно не нужно.

### 1.4 Смена устройства на ходу (без перезапуска процесса)

В API 0.23 нет метода «переключить sink на другое устройство». Модель такая:
`MixerDeviceSink` владеет `cpal::Stream`; при его дропе воспроизведение прекращается
(см. 1.2). Поэтому смена устройства = **пересоздание sink и переподключение плееров**:

```rust
// было: sink1, players...
// drop(sink1);                  // звук останавливается
let sink2 = rodio::DeviceSinkBuilder::from_device(new_device)?.open_stream()?;
let player2 = rodio::Player::connect_new(&sink2.mixer());
player2.append(new_source);      // новый плеер на новом устройстве
```

Процесс при этом не перезапускается, но **позиция воспроизведения не переносится
автоматически**: её надо сохранить (`player.get_pos()`), затем в новом плеере вызвать
`try_seek(pos)`. Это следствие того, что `MixerSource` не умеет seek (см. 2.2), а новый
`Player` создаётся пустым.

---

## 2. `rodio::Player` в 0.23

Все методы ниже **существуют** (проверено по
[docs.rs/rodio/0.23.0/rodio/struct.Player.html](https://docs.rs/rodio/0.23.0/rodio/struct.Player.html)).
Важно: типа `Sink` в 0.23 больше нет — он переименован в `Player` (в списке Structs
корневой страницы только `Player`, `SpatialPlayer`).

```rust
pub struct Player { /* private fields */ }

// конструкторы
pub fn connect_new(mixer: &Mixer) -> Player
pub fn new() -> (Player, SourcesQueueOutput)

// очередь
pub fn append<S>(&self, source: S)
where
    S: Source + Send + 'static,
    f32: FromSample<S::Item>;

pub fn clear(&self)            // очищает очередь и ставит на паузу
pub fn skip_one(&self)         // к следующему Source
pub fn len(&self) -> usize     // сколько Source в очереди
pub fn empty(&self) -> bool    // очередь пуста
pub fn sleep_until_end(&self)  // блокирующий сон до конца
pub fn detach(self)            // уничтожить Player, не останавливая звук

// управление
pub fn play(&self)
pub fn pause(&self)
pub fn is_paused(&self) -> bool
pub fn stop(&self)             // останавливает, опустошая очередь
pub fn volume(&self) -> Float
pub fn set_volume(&self, value: Float)
pub fn speed(&self) -> f32
pub fn set_speed(&self, value: f32)

// позиция
pub fn get_pos(&self) -> Duration
pub fn try_seek(&self, pos: Duration) -> Result<(), SeekError>
```

### 2.1 Очерёдность

Да, `Player` играет источники **последовательно**. Дословно из корневой документации:
«`Player` plays its input sources sequentially, one after another. To play sounds in
simultaneously in parallel, use `mixer::Mixer` instead.» И про `append`: «It will be played
when all the previous sounds have been played.»

### 2.2 Может ли `Player` делать seek?

Да — `try_seek(&self, pos: Duration) -> Result<(), SeekError>`, причём `&self`
(не `&mut self`), то есть вызывается из другого потока/из UI.

Документированная семантика (цитата):
- «This blocks between 0 and ~5 milliseconds.»
- «As long as the duration of the source is known, seek is guaranteed to saturate at the
  end of the source» — при известной длительности seek за конец насыщается концом.
- Ошибки: `SeekError::NotSupported`, если хотя бы один из вложенных источников не умеет
  seek; ошибка реализации; при неизвестной длительности seek за конец может вернуть ошибку.

Ограничение, которое важно для архитектуры: `MixerSource::try_seek` **всегда** возвращает
`Err(SeekError::NotSupported { .. })` — это видно в исходнике
([docs.rs/rodio/0.23.0/src/rodio/mixer.rs.html](https://docs.rs/rodio/0.23.0/src/rodio/mixer.rs.html), строки 104–109).
Значит seek делается на `Player`/`Decoder`, а не на миксере.

---

## 3. Два источника одновременно с независимой громкостью (кроссфейд)

### 3.1 Что есть в 0.23, а чего нет

Проверено по [rodio::source](https://docs.rs/rodio/0.23.0/rodio/source/index.html) и
[Source trait](https://docs.rs/rodio/0.23.0/rodio/source/trait.Source.html):

| Механизм | Есть? | Громкость на ходу? |
|---|---|---|
| `Mixer::add(source)` | да | нет (у `Mixer` только `add`) |
| `source::Amplify` / `Source::amplify(value)` | да | нет — коэффициент задаётся при создании |
| `DynamicMixer` | **нет** (в 0.23 такого типа нет) | — |
| `Player` на каждый источник | да | да, `set_volume(&self)` |
| `Source::take_crossfade_with(other, dur)` | да | нет, но сразу даёт кроссфейд |
| `Source::linear_gain_ramp(dur, start, end, clamp_end)` | да | нет, но даёт рамп |
| `Source::fade_in` / `fade_out` | да | нет |

`Mixer::add` — единственный метод `Mixer`:

```rust
pub fn add<T>(&self, source: T)
where
    T: Source + Send + 'static,
```
([rodio::mixer::Mixer](https://docs.rs/rodio/0.23.0/rodio/mixer/struct.Mixer.html); `Mixer: Clone + Send + Sync`)

`Amplify` задаётся при конструировании: `fn amplify(self, value: Float) -> Amplify<Self>`,
`fn amplify_decibel(self, value: Float) -> Amplify<Self>`,
`fn amplify_normalized(self, value: Float) -> Amplify<Self>` — все принимают `value` **по
значению**, то есть коэффициент фиксируется в момент сборки цепочки.

### 3.2 Рабочий подход для кроссфейда: по `Player` на трек

`Player::connect_new(&mixer)` может быть вызван несколько раз на одном и том же `Mixer`
(`&Mixer`, а `Mixer: Clone + Send + Sync`), и у каждого `Player` свой `set_volume(&self)`.
`Player: Send + Sync` (см. Auto Trait Implementations на странице `Player`), поэтому
громкость можно менять из другого потока.

```rust
use rodio::{Decoder, MixerDeviceSink, Player};
use std::fs::File;
use std::time::Duration;

let sink = rodio::DeviceSinkBuilder::open_default_sink()?;
let mixer = sink.mixer();

// Два независимых плеера на одном устройстве
let a = Player::connect_new(&mixer);
let b = Player::connect_new(&mixer);

a.append(Decoder::try_from(File::open("a.flac")?)?);
b.append(Decoder::try_from(File::open("b.flac")?)?);

a.set_volume(1.0);
b.set_volume(0.0);

// кроссфейд вручную: 20 шагов по 100 мс
for i in 1..=20 {
    let t = i as f32 / 20.0;
    a.set_volume(1.0 - t);
    b.set_volume(t);
    std::thread::sleep(Duration::from_millis(100));
}
```

`set_volume` принимает `Float` (см. п. 0 и «Открытые вопросы» про точность).

### 3.3 Готовый кроссфейд на уровне `Source`

Если нужен именно кроссфейд «хвост A + начало B», в 0.23 есть тип-алиас:

```rust
pub type Crossfade = /* .. */;
fn take_crossfade_with<S: Source>(self, other: S, duration: Duration) -> Crossfade<Self, S>
where
    Self: Sized,
    Self::Item: FromSample<S::Item>;
```
Описание: «Mixes this sound fading out with another sound fading in for the given duration.
Only the crossfaded portion (beginning of self, beginning of other) is returned.»

Ограничение: возвращается **только** кроссфейд-часть, поэтому «доклеить остаток» нужно
вручную (например через `from_iter`/`Mix`). Для полноценного кроссфейда между треками
подход с двумя `Player` (3.2) практичнее.

### 3.4 Ловушка миксера (важно для плеера, который добавляет треки по клику)

Из исходника `mixer.rs`, строки 21–24:

> «Note that mixer without any input source behaves like an `Empty` (not: `Zero`) source, and
> thus, just after appending to a player, the mixer is removed from the player. As a result,
> input sources added to the mixer later might not be forwarded to the player. Add `Zero`
> source to prevent detaching the mixer from player.»

То есть если добавить `MixerSource` в `Player` в момент, когда в миксере нет источников,
`Player` выкинет миксер как исчерпанный, и более поздние `mixer.add(...)` до устройства не
дойдут. Обходной путь, предписанный автором, — заранее вставить `Zero`
([`rodio::source::Zero`](https://docs.rs/rodio/0.23.0/rodio/source/index.html)).

---

## 4. Свой `rodio::Source` в 0.23

### 4.1 Точный трейт

Проверено: [rodio::source::Source](https://docs.rs/rodio/0.23.0/rodio/source/trait.Source.html)

```rust
pub trait Source: Iterator<Item = Sample> {
    // обязательные
    fn current_span_len(&self) -> Option<usize>;
    fn channels(&self) -> ChannelCount;
    fn sample_rate(&self) -> SampleRate;
    fn total_duration(&self) -> Option<Duration>;

    // предоставляемые (signature выборочно)
    fn is_exhausted(&self) -> bool { ... }
    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> { ... }
    fn amplify(self, value: Float) -> Amplify<Self>;
    fn amplify_decibel(self, value: Float) -> Amplify<Self>;
    fn amplify_normalized(self, value: Float) -> Amplify<Self>;
    fn mix<S>(self, other: S) -> Mix<Self, S> where S: Source;
    fn take_crossfade_with<S: Source>(self, other: S, duration: Duration) -> Crossfade<Self, S>;
    fn fade_in(self, duration: Duration) -> FadeIn<Self>;
    fn fade_out(self, duration: Duration) -> FadeOut<Self>;
    fn linear_gain_ramp(self, duration: Duration, start_value: Float, end_value: Float, clamp_end: bool) -> LinearGainRamp<Self>;
    fn take_duration(self, duration: Duration) -> TakeDuration<Self>;
    fn delay(self, duration: Duration) -> Delay<Self>;
    fn skip_duration(self, duration: Duration) -> SkipDuration<Self>;
    fn speed(self, ratio: f32) -> Speed<Self>;
    fn low_pass(self, freq: u32) -> BltFilter<Self>;
    fn high_pass(self, freq: u32) -> BltFilter<Self>;
    fn low_pass_with_q(self, freq: u32, q: Float) -> BltFilter<Self>;
    fn high_pass_with_q(self, freq: u32, q: Float) -> BltFilter<Self>;
    fn pausable(self, initially_paused: bool) -> Pausable<Self>;
    fn skippable(self) -> Skippable<Self>;
    fn stoppable(self) -> Stoppable<Self>;
    fn track_position(self) -> TrackPosition<Self>;
    fn buffered(self) -> Buffered<Self>;
    fn repeat_infinite(self) -> Repeat<Self>;
    fn limit(self, settings: LimitSettings) -> Limit<Self>;
    fn distortion(self, gain: Float, threshold: Float) -> Distortion<Self>;
    fn periodic_access<F>(self, period: Duration, access: F) -> PeriodicAccess<Self, F>
        where F: FnMut(&mut Self);
    // ... и др.
}
```

**Про associated types — важная поправка к формулировке вопроса:** в 0.23 у `Source`
**нет** associated-типов `Item` и `IntoIter`. `Item` наследуется от `Iterator`
(`Item = Sample`), а `IntoIter` из трейта удалён. Старые реализации с
`type Item = i16; type IntoIter = ...;` для 0.23 не скомпилируются.

Типы-алиасы (`rodio::{Sample, Float, ChannelCount, SampleRate, BitDepth}`):
- `ChannelCount` и `SampleRate` — **NonZero**-типы («Can never be Zero»), а не `u16`/`u32`.
  Для литералов есть макрос `rodio::nz!` («Equivalent to `const {
  core::num::NonZero::new($n).unwrap() }`»).
- `Sample` — «Represents value of a single sample. Silence corresponds to `0.0`. The expected
  amplitude range is -1.0…1.0».
- `Float` — «Floating point type used for internal calculations. Can be configured to be
  either `f32` (default) or `f64` using the `64bit` feature flag.»

### 4.2 `current_span_len` — семантика (цитата из доков)

- «Returns the number of samples before the current span ends. `None` means "infinite" or
  "until the sound ends". Sources that return `Some(x)` should return `Some(0)` if and only
  if when there's no more data.»
- «After the engine has finished reading the specified number of samples, it will check
  whether the value of `channels()` and/or `sample_rate()` have changed.»
- **Frame Alignment:** «Span lengths must be multiples of the channel count to ensure spans
  end on frame boundaries. … Returning a span length that is not a multiple of `channels()`
  will cause channel misalignment issues.»
- «Note: This returns the total span size, not the remaining samples. Use
  `Iterator::size_hint` to determine how many samples remain in the iterator.»

Проще всего возвращать `None` (постоянный формат) — так делает и сам `MixerSource`.

### 4.3 Минимальная рабочая реализация

Минимальный источник, отдающий N сэмплов синуса (структура повторяет примеры из доков
`sine`/`uniform_source_iterator`):

```rust
use rodio::source::Source;
use rodio::{ChannelCount, SampleRate};
use std::time::Duration;

struct MyTone {
    pos: usize,
    len: usize,           // всего сэмплов (interleaved)
    freq: f32,
    phase: f32,
    channels: ChannelCount,
    sample_rate: SampleRate,
}

impl Iterator for MyTone {
    type Item = f32;      // = rodio::Sample при фичах по умолчанию

    fn next(&mut self) -> Option<Self::Item> {
        if self.pos >= self.len {
            return None;
        }
        let two_pi = std::f32::consts::TAU;
        let step = two_pi * self.freq / self.sample_rate.get() as f32;
        let s = self.phase.sin() * 0.2;
        self.phase = (self.phase + step) % two_pi;
        self.pos += 1;
        Some(s)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let rem = self.len - self.pos;
        (rem, Some(rem))
    }
}

impl Source for MyTone {
    fn current_span_len(&self) -> Option<usize> { None }

    fn channels(&self) -> ChannelCount { self.channels }

    fn sample_rate(&self) -> SampleRate { self.sample_rate }

    fn total_duration(&self) -> Option<Duration> {
        let frames = self.len as u64 / self.channels.get() as u64;
        Some(Duration::from_secs_f64(
            frames as f64 / self.sample_rate.get() as f64,
        ))
    }
    // try_seek не переопределяем — будет SeekError::NotSupported
}
```

Создание (с `nz!`):

```rust
let src = MyTone {
    pos: 0,
    len: 48_000 * 2,                  // 1 c стерео
    freq: 440.0,
    phase: 0.0,
    channels: rodio::nz!(2),
    sample_rate: rodio::nz!(48_000),
};
player.append(src);
```

> ⚠️ Про `type Item`. На docs.rs у `Decoder` и `MixerSource` показан `Item = f64`
> ([Decoder](https://docs.rs/rodio/0.23.0/rodio/decoder/struct.Decoder.html),
> [MixerSource](https://docs.rs/rodio/0.23.0/rodio/mixer/struct.MixerSource.html)),
> а в `Player::append` стоит bound `f32: FromSample<S::Item>`. При этом в доках сказано,
> что по умолчанию используются 32-битные float. Похоже, docs.rs собрал крейт с фичей
> `64bit`; я это **не подтвердил** — см. «Открытые вопросы». Практический вывод: пишите
> `type Item = rodio::Sample;` вместо жёсткого `f32`, тогда реализация не зависит от фичи.

### 4.4 Семантика `Source::try_seek`

```rust
fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> { ... }  // provided
```
- Дефолтная реализация возвращает `SeekError::NotSupported`; переопределяйте, если ваш
  источник умеет позиционироваться.
- «As long as the duration of the source is known, seek is guaranteed to saturate at the end
  of the source» — `try_seek(60s)` на 42-секундном источнике даст позицию 42 с.
- «It will return an error if an implementation ran into one during the seek.»
- «Seeking beyond the end of a source might return an error if the total duration of the
  source is not known.»

---

## 5. `rodio::Decoder` в 0.23: форматы, фичи, seek

### 5.1 Тип и конструкторы

```rust
pub struct Decoder<R: Read + Seek>(/* private fields */);

impl<R: Read + Seek + Send + Sync + 'static> Decoder<R> {
    pub fn builder() -> DecoderBuilder<R>
    pub fn new(data: R) -> Result<Self, DecoderError>
    pub fn new_looped(data: R) -> Result<LoopedDecoder<R>, DecoderError>

    // с подсказкой формата
    pub fn new_wav(data: R)    -> Result<Self, DecoderError>;  // hound | symphonia-wav
    pub fn new_flac(data: R)   -> Result<Self, DecoderError>;  // claxon | symphonia-flac
    pub fn new_vorbis(data: R) -> Result<Self, DecoderError>;  // lewton | symphonia-vorbis
    pub fn new_mp3(data: R)    -> Result<Self, DecoderError>;  // minimp3 | symphonia-mp3
    pub fn new_aac(data: R)    -> Result<Self, DecoderError>;  // symphonia-aac
    pub fn new_mp4(data: R)    -> Result<Self, DecoderError>;  // symphonia-isomp4
}
```

`Decoder` реализует `TryFrom<File>`, `TryFrom<BufReader<R>>`, `TryFrom<Cursor<T>>`
(см. списки impl на [странице Decoder](https://docs.rs/rodio/0.23.0/rodio/decoder/struct.Decoder.html)).

Билдер (пример из доков):

```rust
let decoder = Decoder::builder()
    .with_data(file)
    .with_hint("mp3")
    .with_gapless(true)
    .build()?;
```

> Заметьте: у `Decoder` bound `R: Read + Seek`, то есть **источник обязан быть
> seek-способным** уже на уровне типа.

### 5.2 Поддерживаемые форматы и точные имена фич

Из корневой документации крейта: «Symphonia is the default decoder library. Rodio supports
enabling all of Symphonia's codecs using the `symphonia-all` feature or enabling specific
codecs using one of the `symphonia-{codec name}` features. **By default, decoders for the
most common file types (flac, mp3, mp4, vorbis, wav) are enabled.**»

Точный список фич (40 фич, 19 по умолчанию) —
[docs.rs/crate/rodio/0.23.0/features](https://docs.rs/crate/rodio/0.23.0/features):

Фичи-«алиасы» (то, что удобно писать в Cargo.toml):

| Фича | Разворачивается в |
|---|---|
| `flac` (default) | `symphonia-flac` → `symphonia/flac` |
| `mp3` (default) | `symphonia-mp3` → `symphonia/mp3` |
| `mp4` (default) | `symphonia-aac` + `symphonia-isomp4` |
| `vorbis` (default) | `symphonia-ogg` + `symphonia-vorbis` |
| `wav` (default) | `symphonia-pcm` + `symphonia-wav` |
| `playback` (default) | dep `cpal ^0.18.2` |
| `recording` (default) | dep `cpal`, dep `rtrb` |
| `dither` (default) | `noise` → `rand`, `rand_distr` |

Остальные, доступные вручную: `symphonia-all` (= `symphonia/all-codecs` +
`all-formats`), `symphonia-adpcm`, `symphonia-aiff`, `symphonia-alac`, `symphonia-caf`,
`symphonia-mkv`, `symphonia-mp1`, `symphonia-mp2`, `symphonia-mpa`, `symphonia-simd`,
`claxon`, `hound`, `lewton`, `minimp3`, `tracing`, `64bit`, `wav_output`, `experimental`,
`crossbeam-channel`, `wasm-bindgen`.

**Важно:**
- **AAC/m4a**: только через symphonia — `mp4` = `symphonia-aac` + `symphonia-isomp4`.
  Это дефолт, отдельно включать не нужно.
- **Opus-фичи нет вообще.** Ни `opus`, ни `symphonia-opus` в списке 40 фич rodio 0.23 нет.
  Значит `.opus` (Ogg Opus) через `rodio::Decoder` **не декодируется**.
- Альтернативные декодеры (`claxon`, `hound`, `lewton`, `minimp3`) дают MIT/Apache-2.0
  вместо MPL-2.0 у symphonia — это прямо упомянуто как причина их существования:
  «the alternative decoders are all licensed under either MIT or Apache 2.0 while Symphonia
  is licensed under MPL-2.0».

### 5.3 Поддерживает ли `Decoder` seek?

Да. Три независимых подтверждения:
1. Bound типа: `Decoder<R: Read + Seek>` — без `Seek` декодер не создать.
2. `Decoder` реализует `Source`, а `Source::try_seek` — часть трейта; `Player::try_seek`
   работает именно через него.
3. `Decoder::new_looped` существует отдельно, что подразумевает seek внутри декодера для
   перезапуска.

Ограничение по формату: symphonia-демуксеры поддерживают seek не все (например у CAF в
таблице README нет gapless, а у ISO/MP4 и MKV «No» в колонке Gapless — это про gapless,
не про seek; про seek явных оговорок в доках rodio нет). Если `try_seek` вернёт
`SeekError::NotSupported` — обрабатывайте как «перемотка недоступна для этого файла».

---

## 6. `symphonia` 0.6.1: кодеки и **вопрос про Opus**

### 6.1 Список кодеков (проверено)

[docs.rs/symphonia/0.6.1/symphonia/](https://docs.rs/symphonia/0.6.1/symphonia/) — таблица
Codecs:

| Codec | Feature | Gapless | Default |
|---|---|---|---|
| AAC-LC | `aac` | No | No |
| ADPCM | `adpcm` | Yes | Yes |
| ALAC | `alac` | Yes | No |
| FLAC | `flac` | Yes | Yes |
| MP1 | `mp1`, `mpa` | No | No |
| MP2 | `mp2`, `mpa` | No | No |
| MP3 | `mp3`, `mpa` | Yes | No |
| PCM | `pcm` | Yes | Yes |
| **Vorbis** | `vorbis` | Yes | Yes |

Форматы: AIFF (`aiff`), CAF (`caf`), ISO/MP4 (`isomp4`), MKV/WebM (`mkv`, default),
**OGG (`ogg`, default)**, Wave (`wav`, default).

### 6.2 Opus: **нет, не декодирует**

Это подтверждается тремя источниками, и все они согласуются:

1. **Таблица кодеков в доках 0.6.1** (см. 6.1) — Opus в ней отсутствует.
2. **Список фич 0.6.1** — 29 фич, ни одной `opus`
   ([docs.rs/crate/symphonia/0.6.1/features](https://docs.rs/crate/symphonia/0.6.1/features)).
   Там есть `aac`, `alac`, `mp1`, `mp2`, `mp3`, `mpa`, `flac`, `pcm`, `vorbis`, `adpcm`, но
   `opus` нет.
3. **README на теге v0.6.1** — Opus присутствует в таблице, но со статусом `-`
   («In work or not started yet»), а имя крейта `symphonia-codec-opus` **не оформлено
   ссылкой**, в отличие от всех существующих крейтов:
   `| Opus | - | - | opus | Yes | symphonia-codec-opus |`
   ([raw README v0.6.1](https://raw.githubusercontent.com/pdeljanov/Symphonia/v0.6.1/README.md)).
   Там же в «Third-party Demuxers and Decoders» указан `symphonia-adapter-libopus` —
   «Opus via. `libopus`».

То есть строка `opus` в README — это **дорожная карта**, а не существующая фича. Опираться
на неё как на «уже есть» нельзя. Также в README есть `WavPack` и `HE-AAC` со статусом `-`
и без фичи в docs.rs — та же картина.

> Дополнительно: `CHANGELOG.md` на теге `v0.6.1` отдаёт **404**
> (`https://raw.githubusercontent.com/pdeljanov/Symphonia/v0.6.1/CHANGELOG.md`), поэтому
> проверить историю изменений по changelog не удалось; вывод об Opus сделан по трём
> источникам выше.

### 6.3 Правильный стек для `.opus` (Ogg Opus)

Чисто-Rust декодера Opus в экосистеме нет (symphonia-codec-opus не существует). Рабочий
путь — `ogg` (контейнер, чистый Rust) + `opus` (безопасные биндинги к libopus, C).

Проверенные версии:

| Crate | Версия | Лицензия | Опубликован | Примечание |
|---|---|---|---|---|
| `ogg` | **0.9.2** | BSD-3-Clause | 2025-01-12 | чистый Rust, MSRV 1.61 ([crates.io](https://crates.io/api/v1/crates/ogg)) |
| `opus` | **0.4.0** | MIT/Apache-2.0 | 2026-08-23 | «Safe Rust bindings for libopus» ([crates.io](https://crates.io/api/v1/crates/opus)) |
| `audiopus_sys` | **0.2.2** | ISC | 2021-04-22 | FFI к Opus, «dynamically or statically linked for Windows and UNIX» ([crates.io](https://crates.io/api/v1/crates/audiopus_sys)) |

`audiopus_sys` 0.2.2 — транзитивная зависимость `opus`. В крейте **вендорены исходники
libopus** (в метаданных crates.io видно 194 файла C и 109 заголовков, ~35.9k строк C), а
фичи называются `static`, `dynamic`, `generate_binding` (+ `default`). То есть линковка
статическая или динамическая, а исходники C едут внутри crate-архива — интернет на этапе
сборки не нужен, но **C-компилятор нужен** (см. раздел про Cargo.toml).

#### API декодирования

`ogg` ([docs.rs/ogg/0.9.2](https://docs.rs/ogg/0.9.2/ogg/),
[PacketReader](https://docs.rs/ogg/0.9.2/ogg/reading/struct.PacketReader.html)) — важно:
`PacketReader` реэкспортируется в корень крейта (`pub use crate::reading::PacketReader;`),
поэтому `ogg::PacketReader` валиден, но страница документации лежит в `ogg::reading`:

```rust
pub fn new(rdr: T) -> PacketReader<T>                      // T: Read + Seek
pub fn new_with_page_parse_opts(rdr: T, opts: impl Into<Arc<PageParsingOptions>>) -> PacketReader<T>
pub fn read_packet(&mut self) -> Result<Option<Packet>, OggReadError>   // Ok(None) = конец потока
pub fn read_packet_expected(&mut self) -> Result<Packet, OggReadError>  // Err при конце
pub fn seek_absgp(&mut self, stream_serial: Option<u32>, pos_goal: u64) -> Result<bool, OggReadError>
pub fn seek_bytes(&mut self, pos: SeekFrom) -> Result<u64, std::io::Error>
pub fn into_inner(self) -> T
```

`opus::Decoder`
([docs.rs/opus/0.4.0](https://docs.rs/opus/0.4.0/opus/struct.Decoder.html)):

```rust
pub fn new(sample_rate: u32, channels: Channels) -> Result<Decoder>
pub fn decode_float(&mut self, input: &[u8], output: &mut [f32], fec: bool) -> Result<usize>
pub fn decode(&mut self, input: &[u8], output: &mut [i16], fec: bool) -> Result<usize>
pub fn get_nb_samples(&self, packet: &[u8]) -> Result<usize>
pub fn set_gain(&mut self, gain: i32) -> Result<()>
```

- `decode_float` возвращает «the number of samples **per channel** decoded from the packet».
- «To represent packet loss, pass an empty slice `&[]`» (это же и для FEC-режима, `fec=true`).
- `set_gain` — в Q8 dB: `gain = pow(10, x / (20.0 * 256))`, диапазон -32768..32768.

Схема цикла (скомпоновано из проверенных сигнатур; **это эскиз, а не скомпилированный
код** — `Channels::Stereo` и разбор OpusHead нужно сверить с доками `opus`):

```rust
use ogg::PacketReader;
use opus::{Channels, Decoder};

let mut rdr = PacketReader::new(std::fs::File::open("track.opus")?);
let mut dec = Decoder::new(48_000, Channels::Stereo)?;
let mut pcm = vec![0f32; 5760 * 2];   // Max 120 ms @48k, стерео

while let Some(packet) = rdr.read_packet()? {
    // Первые два пакета — OpusHead / OpusTags (идентификация + комментарии),
    // их надо распарсить и пропустить, а не декодировать как аудио.
    let n = dec.decode_float(&packet.data, &mut pcm, false)?;
    let frames = &pcm[..n * 2];       // interleaved stereo
    // frames -> свой rodio::Source
}
```

Два обязательных нюанса:
- Opus в Ogg всегда 48 кГц на выходе (внутреннее представление Opus), а входные данные
  содержат пре-скью (pre-skip) и конечный padding — для gapless нужно вычитать pre-skip из
  OpusHead и обрезать хвост. В этой сессии я это **не проверял по докам**; вынесено в
  «Открытые вопросы», но игнорировать нельзя, иначе треки будут «съезжать» на десятки мс.
- `Packet` из `ogg` — это структура с полем `data` (проверено косвенно: `read_packet`
  возвращает `ogg::Packet`; точные поля см. в «Открытых вопросах»).

**Альтернатива, которую стоит проверить до реализации:** `symphonia-adapter-libopus`
(из README symphonia) — адаптер Opus в фреймворк symphonia через libopus. Если он живой,
можно оставить единый конвейер symphonia. Версию/лицензию/актуальность я не проверял.

---

## 7. `symphonia` 0.6: минимальный цикл декодирования и отличия от 0.5

Источник: официальный [GETTING_STARTED.md на теге v0.6.1](https://raw.githubusercontent.com/pdeljanov/Symphonia/v0.6.1/GETTING_STARTED.md)
(«Last updated for `v0.6.0`») + [docs.rs/symphonia-core/0.6.1](https://docs.rs/symphonia-core/0.6.1/symphonia_core/index.html).

### 7.1 Точные пути модулей

Крейт реэкспортирует ядро: `pub use symphonia_core as core;`
([docs.rs/symphonia/0.6.1](https://docs.rs/symphonia/0.6.1/symphonia/)). Отсюда все пути
вида `symphonia::core::...`. Модули `symphonia_core` 0.6.1:
`audio`, `checksum`, `codecs`, `common`, `dsp`, `errors`, `formats`, `io`, `meta`,
`packet`, `subtitle`, `units`, `util`, `video`.

Ключевые типы 0.6 (проверено по примеру и по индексам модулей):

```rust
symphonia::core::io::MediaSourceStream::new(Box::new(src), Default::default())
symphonia::core::io::ReadOnlySource::new(reader)         // для не-seekable источников
symphonia::core::formats::probe::Hint                    // ← ПУТЬ ИЗМЕНИЛСЯ
symphonia::core::formats::{FormatOptions, TrackType}
symphonia::core::meta::MetadataOptions
symphonia::core::codecs::audio::AudioDecoderOptions
symphonia::core::audio::GenericAudioBufferRef
symphonia::core::errors::Error
symphonia::default::{get_probe, get_codecs}
```

Подтверждение пути `Hint`: модуль `formats::probe` существует и содержит `Hint`, `Probe`,
`ProbeOptions`, `Anchors`, `Score`
([docs.rs/symphonia-core/0.6.1/symphonia_core/formats/probe](https://docs.rs/symphonia-core/0.6.1/symphonia_core/formats/probe/index.html)).
В 0.5 путь был `symphonia::core::probe::Hint`.

> ⚠️ В самом `GETTING_STARTED.md` есть **внутреннее противоречие**: первый пример
> импортирует `symphonia::core::probe::Hint`, а последующие — 
> `symphonia::core::formats::probe::Hint`. Прав последний: `probe` в 0.6.1 живёт внутри
> `formats` (проверено ссылкой выше). При компиляции ориентируйтесь на
> `symphonia::core::formats::probe::Hint`.

### 7.2 Минимальный цикл (адаптировано из GETTING_STARTED, v0.6)

```rust
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

let src = std::fs::File::open(path)?;
let mss = MediaSourceStream::new(Box::new(src), Default::default());

let mut hint = Hint::new();
hint.with_extension("flac");

let meta_opts: MetadataOptions = Default::default();
let fmt_opts: FormatOptions = Default::default();

let mut format = symphonia::default::get_probe()
    .probe(&hint, mss, fmt_opts, meta_opts)?;

let track = format.default_track(TrackType::Audio).expect("no audio track");
let dec_opts: AudioDecoderOptions = Default::default();

let mut decoder = symphonia::default::get_codecs()
    .make_audio_decoder(
        track.codec_params.as_ref().expect("codec parameters missing").audio().unwrap(),
        &dec_opts,
    )?;

let track_id = track.id;

loop {
    let packet = match format.next_packet() {
        Ok(Some(packet)) => packet,
        Ok(None) => break,                              // ← конец потока (было Err в 0.5)
        Err(Error::ResetRequired) => break,             // сменился список треков
        Err(err) => return Err(err.into()),
    };

    while !format.metadata().is_latest() {
        format.metadata().pop();
        if let Some(_rev) = format.metadata().current() { /* upsert метаданных */ }
    }

    if packet.track_id != track_id { continue; }

    match decoder.decode(&packet) {
        Ok(decoded) => {
            // GenericAudioBufferRef
            let mut out: Vec<f32> = Vec::new();
            decoded.copy_to_vec_interleaved(&mut out);
            // out -> свой rodio::Source
        }
        Err(Error::IoError(_)) | Err(Error::DecodeError(_)) => continue,
        Err(err) => return Err(err.into()),
    }
}
```

Получение сэмплов из `GenericAudioBufferRef` (из доков):
`decoded.copy_to_vec_interleaved(&mut out)`,
`decoded.copy_bytes_to_vec_interleaved_as::<i24>(&mut out)`,
`decoded.copy_to_vecs_planar(&mut out)`.

### 7.3 Отличия 0.5 → 0.6 (то, что реально меняет код)

| 0.5 | 0.6.1 |
|---|---|
| `symphonia::core::probe::Hint` | `symphonia::core::formats::probe::Hint` |
| `get_probe().format(&hint, mss, fmt, meta)` | `get_probe().probe(&hint, mss, fmt, meta)` |
| `fmt.next_packet() -> Result<Packet>`; конец = `Error::IoError(UnexpectedEof)` | `next_packet() -> Result<Option<Packet>>`; конец = `Ok(None)` |
| `get_codecs().make(&params, &opts)` | `get_codecs().make_audio_decoder(&audio_params, &opts)` |
| `DecoderOptions` | `AudioDecoderOptions` (есть поле `gapless`) |
| `track.codec_params: Option<CodecParameters>` | тот же `Option`, но доступ через `.as_ref().expect(..).audio().unwrap()` — параметры разделены по типам треков |
| `Track` по `id`, `default_track()` | то же + `default_track(TrackType::Audio)`; в 0.6 появились video/subtitle (`exp-video-codecs`, `exp-subtitle-codecs`) |
| декодер возвращал `AudioBufferRef` | `GenericAudioBufferRef` + крейт `symphonia-core/audio` с трейтами `Audio`, `AudioMut`, `AudioBytes` |
| — | `ReadOnlySource` для не-seekable источников |
| — | `ProbeOptions`, `Anchors`, `Score` в `formats::probe` |

`MediaSourceStream` и `FormatOptions`/`MetadataOptions` сохранились; `MediaSource` —
композитный трейт из `std::io::Read` + `std::io::Seek`, реализован для `File` и `Cursor`.

MSRV symphonia 0.6.x = **1.85** (из README, «incrementing the MSRV is a SemVer breaking
change»). Лицензия — **MPL-2.0**.

---

## 8. ReplayGain / EBU R128

### 8.1 `ebur128` — рекомендую

- Версия: **0.1.11**, лицензия **MIT**, опубликован **2026-10-26**, MSRV **1.60**
  ([crates.io version API](https://crates.io/api/v1/crates/ebur128/0.1.11)).
- Чистый Rust (в crate только Rust-файлы + один C-заголовок для опциональных тестов;
  фича `c-tests` тянет `cc` **только для тестов**), то есть **C-тулчейн для обычной сборки
  не нужен**.
- Автор — Sebastian Dröge (sdroege), что для аудио-крейтов хороший сигнал.
- Реализует M/S/I режимы (EBU TECH 3341), LRA (EBU TECH 3342), true peak, и
  «Supports all samplerates by recalculation of the filter coefficients».

API ([docs.rs/ebur128/0.1.11](https://docs.rs/ebur128/0.1.11/ebur128/struct.EbuR128.html)):

```rust
pub fn new(channels: u32, rate: u32, mode: Mode) -> Result<Self, Error>

// кормление сэмплами (interleaved)
pub fn add_frames_f32(&mut self, frames: &[f32]) -> Result<(), Error>
pub fn add_frames_f64(&mut self, frames: &[f64]) -> Result<(), Error>
pub fn add_frames_i16(&mut self, frames: &[i16]) -> Result<(), Error>
pub fn add_frames_i32(&mut self, frames: &[i32]) -> Result<(), Error>
// planar
pub fn add_frames_planar_f32(&mut self, frames: &[&[f32]]) -> Result<(), Error>

// результаты
pub fn loudness_global(&self)     -> Result<f64, Error>   // LUFS, integrated
pub fn loudness_range(&self)      -> Result<f64, Error>   // LRA, LU
pub fn loudness_momentary(&self)  -> Result<f64, Error>   // 400 ms, LUFS
pub fn loudness_shortterm(&self)  -> Result<f64, Error>   // 3 s, LUFS
pub fn true_peak(&self, ch: u32)  -> Result<f64, Error>   // dBTP: 20*log10(out)
pub fn sample_peak(&self, ch: u32)-> Result<f64, Error>   // dBFS: 20*log10(out)
pub fn relative_threshold(&self)  -> Result<f64, Error>
pub fn reset(&mut self)
```

Пример:

```rust
use ebur128::{EbuR128, Mode};

let mut meter = EbuR128::new(2, 48_000, Mode::I | Mode::LRA)?;
// ... по мере декодирования:
meter.add_frames_f32(&interleaved_stereo)?;
// в конце:
let integrated_lufs = meter.loudness_global()?;
let gain_db = TARGET_LUFS - integrated_lufs;   // см. «Открытые вопросы» про TARGET_LUFS
```

Есть также `loudness_global_multiple` + `seed_frames_*` для параллельного анализа длинных
файлов по чанкам (документированная схема с перекрытием 400 мс).

### 8.2 Прочие крейты

- **`replaygain`** и **`loudness`** на crates.io я **не проверял** в этой сессии, поэтому
  ничего о них не утверждаю. См. «Открытые вопросы» — там перечислено, что именно надо
  добить.
- Практически: считайте integrated LUFS через `ebur128`, а значение тега `REPLAYGAIN_TRACK_GAIN`
  (если он есть в файле) читайте из метаданных symphonia/lofty — это дешевле, чем
  пересчитывать весь трек. `ebur128` нужен для файлов без тегов и для нормализации по
  альбому.

---

## 9. Sample-rate conversion: делает ли это rodio/cpal

**Ответ: rodio конвертирует сам, на уровне миксера. Внешний ресемплер для воспроизведения
не нужен.** Это не догадка — это видно в исходнике `mixer.rs` 0.23.0:

```rust
impl Mixer {
    pub fn add<T>(&self, source: T)
    where
        T: Source + Send + 'static,
    {
        let uniform_source =
            UniformSourceIterator::new(source, self.0.channels, self.0.sample_rate);
        let _ = self.0.pending_tx.send(Box::new(uniform_source));
    }
}
```
([docs.rs/rodio/0.23.0/src/rodio/mixer.rs.html](https://docs.rs/rodio/0.23.0/src/rodio/mixer.rs.html), строки 54–66)

Комментарий к `mixer()` там же: «You can choose the characteristics of the output thanks to
this constructor. **All the sounds added to the mixer will be converted to these values.**»
И там же есть тест `rate_conv`, который подаёт источник 48 кГц в миксер 96 кГц и проверяет
удвоение сэмплов, и тест `channels_conv` (моно → стерео). То есть конвертируются **и
частота, и число каналов**, независимо от того, совпадают ли они с устройством: миксер
создаётся с параметрами OS-Sink.

`UniformSourceIterator` описан как «An iterator that reads from a `Source` and converts the
samples to a specific type, sample-rate and channels count»
([rodio::source](https://docs.rs/rodio/0.23.0/rodio/source/index.html)).

**Оговорка про качество.** В документации не указан алгоритм интерполяции, который
использует `UniformSourceIterator`, и я его не проверял. Для плеера это обычно приемлемо
(это ровно тот путь, которым rodio играет всё), но если нужен hi-fi SRC (например
44.1 → 48 кГц без алиасинга), берите отдельный крейт.

**Рекомендуемый внешний ресемплер, если понадобится: `rubato`**

- Версия **5.1.0**, лицензия **MIT OR Apache-2.0**, опубликован **2026-11-12**, MSRV **1.87**
  ([crates.io API](https://crates.io/api/v1/crates/rubato)).
- Фичи: `default = ["fft_resampler"]`, `log`.
- Чистый Rust, C-тулчейн не нужен.
- Альтернативы `samplerate` и `dasp` я в этой сессии **не проверял** (у `samplerate` есть
  C-зависимость libsamplerate — это тоже не проверено, а лишь повод проверить).

Когда `rubato` реально нужен: оффлайн-обработка, вывод в файл, или если вы делаете
собственный микс-граф в обход `Mixer`. Для обычного воспроизведения через `Mixer` — не нужен.

---

## 10. Biquad EQ

### 10.1 Крейт `biquad`

- Версия **0.6.0**, лицензия **MIT OR Apache-2.0**, опубликован **2026-03-22**, edition 2024,
  ~679 строк Rust, чистый Rust
  ([crates.io version API](https://crates.io/api/v1/crates/biquad/0.6.0)).
- Репозиторий: `github.com/korken89/biquad-rs`.

Типы ([docs.rs/biquad/0.6.0](https://docs.rs/biquad/latest/biquad/)):

```rust
// coefficients
Coefficients::<f32>::from_params(Type, fs: Hertz<f32>, f0: Hertz<f32>, q: f32)
    -> Result<Coefficients<f32>, Errors>

pub enum Type<DBGain> {
    SinglePoleLowPassApprox,
    SinglePoleLowPass,
    LowPass,
    HighPass,
    BandPass,
    Notch,
    AllPass,
    LowShelf(DBGain),
    HighShelf(DBGain),
    PeakingEQ(DBGain),      // ← усиление в дБ внутри варианта
}

// фильтры
DirectForm1::<f32>::new(coeffs)            // лучше при онлайн-перестройке
DirectForm2Transposed::<f32>::new(coeffs)  // лучше для статических фильтров
.run(sample) -> f32                        // trait Biquad
```

Про `PeakingEQ`: «The `LowShelf`, `HighShelf`, and `PeakingEQ` all have a gain value for its
field, and represents the gain, in decibels, that the filter provides.»
([enum Type](https://docs.rs/biquad/0.6.0/biquad/coefficients/enum.Type.html))

Выбор формы: «DF1 is better used when the filter needs retuning online, as it has the
property to introduce minimal artifacts under retuning, while the DF2T is best used for
static filters» — для перестраиваемого эквалайзера в UI берите `DirectForm1`.

Пример для одной полосы (peaking, +6 дБ на 1 кГц, Q=1, 48 кГц):

```rust
use biquad::{Biquad, Coefficients, DirectForm1, Hertz, Type};

let fs = Hertz::<f32>::from_hz(48_000.0).unwrap();
let f0 = Hertz::<f32>::from_hz(1_000.0).unwrap();
let coeffs = Coefficients::<f32>::from_params(Type::PeakingEQ(6.0), fs, f0, 1.0).unwrap();

let mut band = DirectForm1::<f32>::new(coeffs);
let y = band.run(x);
```

`from_params` возвращает `Err`, если частота выше Найквиста или `Q` отрицательный
(сказано в доках крейта).

### 10.2 Реализовать самому — тоже нормально

Фильтр тривиален (~20 строк), и это снимает зависимость. Проверенные коэффициенты RBJ
(peaking EQ) — [W3C Audio EQ Cookbook, Note 08 June 2021](https://www.w3.org/TR/audio-eq-cookbook/):

```
A     = 10^(dBgain/40)
ω0    = 2π f0 / Fs
α     = sin(ω0) / (2Q)
b0    =  1 + αA
b1    = -2 cos ω0
b2    =  1 - αA
a0    =  1 + α/A
a1    = -2 cos ω0
a2    =  1 - α/A
```

Применение (Direct Form 1, с нормализацией на a0):
`y[n] = (b0/a0)x[n] + (b1/a0)x[n-1] + (b2/a0)x[n-2] - (a1/a0)y[n-1] - (a2/a0)y[n-2]`.

Замечание из cookbook про `Q` для peaking: «the EE kind of definition, except for peakingEQ
in which `A·Q` is the classic EE `Q`. That adjustment in definition was made so that a boost
of N dB followed by a cut of N dB for identical Q and f0/Fs results in a precisely flat unity
gain filter» — это важно, если делаете symmetric boost/cut.

### 10.3 Чего нет в rodio

В `Source` есть только `low_pass`, `high_pass`, `low_pass_with_q`, `high_pass_with_q`
(тип `BltFilter`), причём `low_pass` помечен в доках как «**Warning**: Probably buggy».
Peaking/shelf-фильтров в rodio нет. Значит EQ — это либо `biquad`, либо свой `Source`-обёртка
поверх `biquad`/своих коэффициентов.

---

## Cargo.toml

### Вариант A (рекомендуемый): rodio со всеми нужными кодеками

Дефолтные фичи rodio 0.23 уже включают `playback`, `mp3`, `mp4` (AAC + isomp4),
`vorbis`, `flac`, `wav` — то есть mp3, m4a/aac, ogg-vorbis, flac, wav «из коробки»:

```toml
[dependencies]
rodio = "0.23.0"
```

Если нужны ещё ALAC/MKV/MP1/MP2/AIFF/CAF:

```toml
rodio = { version = "0.23.0", features = ["symphonia-all"] }
```

Если нужен минимальный бинарь и контроль над кодеками (осторожно: `default-features =
false` выключает и `playback`!):

```toml
rodio = { version = "0.23.0", default-features = false, features = [
    "playback",      # обязателен: без него нет ни cpal, ни DeviceSinkBuilder
    "mp3",           # symphonia-mp3
    "mp4",           # symphonia-aac + symphonia-isomp4 (m4a/aac)
    "vorbis",        # symphonia-ogg + symphonia-vorbis
    "flac",          # symphonia-flac
    "wav",           # symphonia-pcm + symphonia-wav
] }
```

### Вариант B: symphonia 0.6.1 напрямую

Нужен только если вы делаете **свой** декодер (например чтобы добавить Opus или
контролировать gapless/pre-skip). Помните: это **вторая** копия symphonia рядом с 0.5.5
внутри rodio.

```toml
[dependencies]
symphonia = { version = "0.6.1", features = ["mp3", "aac", "isomp4", "alac", "mkv"] }
# дефолт уже включает: adpcm, flac, mkv, ogg, pcm, vorbis, wav, all-meta, opt-simd
```

MSRV: **1.85+** (symphonia 0.6.x).

### Вариант C: Opus (Ogg Opus) — рекомендуемый путь

```toml
[dependencies]
ogg  = "0.9.2"   # BSD-3-Clause, чистый Rust
opus = "0.4.0"   # MIT/Apache-2.0, тянет audiopus_sys (ISC) + libopus (C)

# опционально, вместо opus-биндингов — если adapter окажется живым:
# symphonia-adapter-libopus = "..."   # версию НЕ проверял
```

### Анализ, метрики, обработка

```toml
[dependencies]
ebur128 = "0.1.11"                                # MIT, чистый Rust
biquad  = "0.6.0"                                 # MIT OR Apache-2.0, чистый Rust
rubato  = { version = "5.1.0", optional = true }  # MIT OR Apache-2.0, MSRV 1.87; нужен только для оффлайн-SRC
```

### Кто требует C-тулчейн (важно для Windows)

| Crate | C-тулчейн | Вендоринг C-исходников | Что нужно на Windows |
|---|---|---|---|
| `cpal` / `rodio` | **да** (Windows: WASAPI через `windows` crate — обычно без C; Linux: ALSA dev-пакеты) | — | на Windows обычно ничего доустанавливать не надо; на Linux — `libasound2-dev`/`alsa-lib-devel` |
| `symphonia` 0.6.1 | **нет**, 100% Rust | — | — |
| `ogg` 0.9.2 | **нет**, чистый Rust | — | — |
| **`opus` 0.4.0 → `audiopus_sys` 0.2.2** | **ДА**: `cc` + cmake/сборочная система для libopus | **да**, исходники libopus лежат внутри crate (`audiopus_sys` ~194 .c файла), сеть при сборке не нужна | MSVC Build Tools (`cl.exe`); для GNU-тулчейна — mingw-w64 + cmake |
| `ebur128` 0.1.11 | **нет** для обычной сборки (C только в фиче `c-tests`) | — | — |
| `biquad` 0.6.0 | **нет** | — | — |
| `rubato` 5.1.0 | **нет** | — | — |

По `audiopus_sys` важно: описание крейта — «FFI-Binding to Opus, **dynamically or statically
linked for Windows and UNIX**», фичи `static`, `dynamic`, `generate_binding`. То есть
статическая линковка (удобнее для распространения одного .exe) настраивается фичей, а не
правкой build.rs. Последний релиз — **2021-04-22**, то есть сборка нетронута 4+ года: это
главный риск C-пути (ломается на новых MSVC/Rust, и починить придётся форком). Проверьте
`cargo build` на Windows **до** того, как закладывать Opus в архитектуру.

Практический вывод: **Opus — единственная часть стека, которая ломает «чистый Rust» и
требует C-тулчейн на Windows.** Если `.opus` не обязателен в v1 — выносите его за фичу
(`features = ["opus"]`) или в отдельный бинарь/плагин, чтобы основная сборка осталась
pure-Rust и без MSVC.

---

## Открытые вопросы

Пункты, которые я **не** смог закрыть по докам в этой сессии. Их надо проверить до
написания кода; часть из них меняет решения.

1. **Точность `Sample`/`Float` в rodio 0.23.** docs.rs показывает `Item = f64` у `Decoder`
   и `MixerSource`, при этом в доках сказано, что по умолчанию `f32`, а `Float` переключается
   фичей `64bit`. Скорее всего docs.rs собрал крейт с `64bit`, но подтверждения нет.
   Проверить: `cargo doc` локально без фич и/или исходник `src/common.rs`. Практика —
   писать `type Item = rodio::Sample`, не завязываясь на `f32`/`f64`.
2. **`cpal::traits::DeviceTrait::name()`** — сигнатуру не открывал. Нужно для выпадающего
   списка устройств. Проверить: `docs.rs/cpal/0.18.2/cpal/traits/trait.DeviceTrait.html`.
3. **`Display`/`DeviceId`**: в cpal 0.18 есть `device_by_id(&DeviceId)`. Не проверял, стоит
   ли хранить `DeviceId` для персистентного выбора устройства между запусками (и одинаково
   ли это работает в WASAPI/ALSA/PulseAudio).
4. **Смена устройства без потери позиции**: описанный в 1.4 путь (drop → recreate →
   `try_seek`) я вывел из документированных ограничений, но **не проверял эмпирически**.
   Отдельно неясно, можно ли держать `Player` живым при дропе sink и переподключить его к
   новому `Mixer` — метода «переподключить» в API нет, так что, похоже, нельзя.
5. **`MixerSource::Item = f64`** при `Source: Iterator<Item = Sample>` — если `Sample`
   окажется `f32`, это рассогласование в доках (баг документации либо следствие сборки с
   `64bit`). См. п. 1.
6. **Алгоритм ресемплинга `UniformSourceIterator`** (линейная интерполяция? sinc?) в доках
   не указан. Влияет на решение «нужен ли `rubato` для качества». Проверить:
   `docs.rs/rodio/0.23.0/src/rodio/source/uniform_source_iterator.rs.html`.
7. **Качество/поведение `Mixer` при добавлении источника посреди воспроизведения**:
   в тесте `added_taking_phase_into_account` видно, что новый источник стартует с
   выравниванием по фазе каналов, но не проверено, нет ли щелчка на стыке (для кроссфейда
   лучше `set_volume` с рампой, а не `add` в середине трека).
8. **Opus, детали**: (а) поля `ogg::Packet` (нужно `.data` для пакета); (б) `opus::Channels`
   — точные варианты (`Stereo`?); (в) обработка `OpusHead`/`OpusTags` и **pre-skip** +
   end-trimming для gapless — не проверял по докам, а без этого позиционирование/длительность
   будут врать; (г) `symphonia-adapter-libopus` — версия, лицензия, поддерживается ли
   (может оказаться лучше, чем `ogg`+`opus` руками).
9. **ReplayGain-таргет**: я сознательно **не** назвал целевое значение LUFS (для
   ReplayGain 2.0 и EBU R128 они разные — обычно -18 и -23 LUFS соответственно), потому что
   не проверил это по первоисточнику в этой сессии. Уточнить по спецификации ReplayGain 2.0
   / EBU R128 перед реализацией нормализации.
10. **Крейты `replaygain` и `loudness`** на crates.io — не проверял вообще (версии, API,
    лицензии, живость). Если нужен именно «ReplayGain», а не EBU R128, проверить их.
11. **`rodio` лицензия** — не подтверждена в этой сессии. Известно только, что symphonia
    под MPL-2.0, а альтернативные декодеры rodio — MIT/Apache-2.0. Для проекта с
    требовательным лицензированием проверить `crates.io/crates/rodio`.
12. **MSRV всего стека**: rodio 0.23 — не проверял; symphonia 0.6.1 — 1.85; rubato 5.1.0 —
    1.87; ebur128 — 1.60; ogg — 1.61. Итоговый MSRV задаёт `rubato` (1.87), если он нужен.
13. **Linux-специфика**: ALSA vs PulseAudio vs PipeWire — какой host выбирает cpal по
    умолчанию и не нужен ли `ALSA`-пакет в CI. Не проверял.
14. **`symphonia::core::probe::Hint` vs `formats::probe::Hint`** — расхождение внутри
    официального GETTING_STARTED; принял `formats::probe::Hint` по индексу модулей, но стоит
    подтвердить компиляцией.

---

## Источники

Только реально открытые в этой сессии URL.

**rodio 0.23.0**
- https://docs.rs/rodio/0.23.0/rodio/
- https://docs.rs/rodio/0.23.0/rodio/stream/index.html
- https://docs.rs/rodio/0.23.0/rodio/stream/struct.DeviceSinkBuilder.html
- https://docs.rs/rodio/0.23.0/rodio/struct.Player.html
- https://docs.rs/rodio/0.23.0/rodio/mixer/index.html
- https://docs.rs/rodio/0.23.0/rodio/mixer/struct.Mixer.html
- https://docs.rs/rodio/0.23.0/rodio/mixer/struct.MixerSource.html
- https://docs.rs/rodio/0.23.0/src/rodio/mixer.rs.html
- https://docs.rs/rodio/0.23.0/rodio/source/index.html
- https://docs.rs/rodio/0.23.0/rodio/source/trait.Source.html
- https://docs.rs/rodio/0.23.0/rodio/decoder/struct.Decoder.html
- https://docs.rs/crate/rodio/0.23.0/features

**cpal 0.18.2** (транзитивно, реэкспортируется rodio)
- https://docs.rs/cpal/0.18.2/cpal/traits/trait.HostTrait.html

**symphonia 0.6.1 / symphonia-core 0.6.1**
- https://docs.rs/symphonia/0.6.1/symphonia/
- https://docs.rs/crate/symphonia/0.6.1/features
- https://docs.rs/symphonia-core/0.6.1/symphonia_core/index.html
- https://docs.rs/symphonia-core/0.6.1/symphonia_core/formats/probe/index.html
- https://raw.githubusercontent.com/pdeljanov/Symphonia/v0.6.1/README.md
- https://raw.githubusercontent.com/pdeljanov/Symphonia/v0.6.1/GETTING_STARTED.md
- https://raw.githubusercontent.com/pdeljanov/Symphonia/v0.6.1/CHANGELOG.md — **404**, файла по этому пути нет

**Opus / Ogg**
- https://crates.io/api/v1/crates/opus
- https://docs.rs/opus/0.4.0/opus/struct.Decoder.html
- https://crates.io/api/v1/crates/ogg
- https://docs.rs/ogg/0.9.2/ogg/
- https://docs.rs/ogg/0.9.2/ogg/reading/struct.PacketReader.html
- https://crates.io/api/v1/crates/audiopus_sys

**Loudness / ReplayGain / DSP**
- https://docs.rs/ebur128/0.1.11/ebur128/
- https://docs.rs/ebur128/0.1.11/ebur128/struct.EbuR128.html
- https://crates.io/api/v1/crates/ebur128/0.1.11
- https://docs.rs/biquad/latest/biquad/ (biquad 0.6.0)
- https://docs.rs/biquad/0.6.0/biquad/coefficients/enum.Type.html
- https://crates.io/api/v1/crates/biquad/0.6.0
- https://crates.io/api/v1/crates/rubato
- https://www.w3.org/TR/audio-eq-cookbook/ (Audio EQ Cookbook, W3C WG Note, 08 June 2021)
