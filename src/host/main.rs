use windows::Win32::{Media::Audio::*, System::Com::*};
type R<T> = Result<T, Box<dyn std::error::Error>>;
fn main() -> R<()> {
    // SAFETY: this standalone main thread owns the COM apartment. All COM objects
    // are scoped to run and destroyed on this thread before uninitialization.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
    }
    let result = intro();
    // SAFETY: paired with the successful CoInitializeEx above on the same thread.
    unsafe {
        CoUninitialize();
    }
    result
}
fn run(arg: &str, engine: Option<&mut E>, table: Option<&Packed<8>>) -> R<()> {
    // SAFETY: requests documented render interfaces on the initialized main
    // thread. Device and enumerator stay live during activation, with no custom
    // activation parameters. MIDI device count takes no pointers.
    let (client, count) = unsafe {
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = en.GetDefaultAudioEndpoint(eRender, eConsole)?;
        (
            device.Activate::<IAudioClient3>(CLSCTX_ALL, None)?,
            midiInGetNumDevs(),
        )
    };
    let silent = arg == "--silent";
    let depth = 2;
    let mut periods = [0u32; 4];
    let [def, step, min, max] = &mut periods;
    let (mut usual, mut shortest) = (0, 0);
    // SAFETY: the initialized audio client supplies a CoTaskMem-owned format
    // with its extension. Read packed fields by value, only reading SubFormat
    // for a valid 22-byte extension. Period pointers are separate live outputs.
    // Free the format exactly once regardless of query or initialization errors.
    let period = unsafe {
        let fmt = client.GetMixFormat()?;
        if fmt.is_null() {
            return Err("missing format".into());
        }
        let result = (|| -> R<u32> {
            let (tag, hz, ch, bits, ext, align) = (
                (*fmt).wFormatTag,
                (*fmt).nSamplesPerSec,
                (*fmt).nChannels,
                (*fmt).wBitsPerSample,
                (*fmt).cbSize,
                (*fmt).nBlockAlign,
            );
            let float = tag == 3
                || (tag == 65534 && ext >= 22 && {
                    let sub = (*fmt.cast::<WAVEFORMATEXTENSIBLE>()).SubFormat;
                    sub == windows::core::GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71)
                });
            client.GetSharedModeEnginePeriod(fmt, def, step, min, max)?;
            client.GetDevicePeriod(Some(&mut usual), Some(&mut shortest))?;
            let exclusive = client.IsFormatSupported(AUDCLNT_SHAREMODE_EXCLUSIVE, fmt, None);
            eprintln!(
                "midi={count} hz={hz} ch={ch} bits={bits} float={float} default/step/min/max={def}/{step}/{min}/{max} device100ns={usual}/{shortest} exclusive_query={exclusive:?}"
            );
            if arg == "--probe" {
                // Query only. Never take exclusive ownership of the device.
                let pcm = WAVEFORMATEX {
                    wFormatTag: 1,
                    nChannels: 2,
                    nSamplesPerSec: 48000,
                    nAvgBytesPerSec: 192000,
                    nBlockAlign: 4,
                    wBitsPerSample: 16,
                    cbSize: 0,
                };
                let support = client.IsFormatSupported(AUDCLNT_SHAREMODE_EXCLUSIVE, &pcm, None);
                eprintln!("exclusive_pcm16_query={support:?}");
                return Ok(0);
            }
            if !(float && hz == 48000 && ch == 2 && bits == 32 && align == 8 && *min > 0) {
                return Err("requires float stereo 48 kHz".into());
            }
            client.InitializeSharedAudioStream(
                AUDCLNT_STREAMFLAGS_EVENTCALLBACK,
                *min,
                fmt,
                None,
            )?;
            Ok(*min)
        })();
        CoTaskMemFree(Some(fmt.cast()));
        result?
    };
    if period == 0 {
        return Ok(());
    }
    let e = engine.unwrap();
    let t = table.unwrap();
    let mut id = None;
    if !silent {
        println!("0 PC  [Enter / Entree]    Esc = quit / quitter");
        if count > 0 {
            println!("MIDI 1..={count}");
        } else {
            println!("No MIDI device / Aucun clavier MIDI detecte");
        }
        let choice = number(0)?;
        if choice > count as usize {
            return Err("Entree MIDI inexistante".into());
        }
        if choice > 0 {
            id = Some((choice - 1) as u32);
        } else {
            println!("AZERTY : Q Z S E D F T G Y H U J K   /   QWERTY : A W S E D F T G Y H U J K");
            println!(
                "Fleches gauche/droite : octave   haut/bas : velocite   Espace : pedale   Retour arriere : couper"
            );
        }
    }
    // SAFETY: unnamed auto-reset event. Event owner is dropped after all COM
    // stream interfaces, including on an error path, by moving client below.
    let wake = Event(unsafe { CreateEventW(None, false, false, None)? });
    let stream = client;
    // SAFETY: stream initialized in event-driven render mode, event stays
    // valid until interfaces are dropped and all calls use the owning thread.
    let (render, capacity, latency) = unsafe {
        stream.SetEventHandle(wake.0)?;
        (
            stream.GetService::<IAudioRenderClient>()?,
            stream.GetBufferSize()?,
            stream.GetStreamLatency()?,
        )
    };
    if capacity < period || capacity > 48000 {
        return Err("unexpected buffer size".into());
    }
    let goal = capacity.min(depth * period);
    let mut scratch = vec![[0f32; 2]; goal as usize];
    let _input = match id {
        Some(n) if n < count => Some(input::Input::open(n)?),
        Some(_) => return Err("unknown input".into()),
        None => None,
    };
    // SAFETY: initial silent buffer has exactly goal frames available before
    // Start. Release transfers ownership back immediately without reading data.
    unsafe {
        render.GetBuffer(goal)?;
        render.ReleaseBuffer(goal, AUDCLNT_BUFFERFLAGS_SILENT.0 as u32)?;
    }
    if !silent {
        if id.is_none() {
            std::thread::spawn(console::run);
        } else {
            println!("MIDI actif. Entree pour quitter.");
            std::thread::spawn(|| {
                let _ = std::io::stdin().read_line(&mut String::new());
                console::DONE.store(true, std::sync::atomic::Ordering::Release);
            });
        }
    }
    // SAFETY: event and priming established. Single owner calls Start once.
    unsafe {
        stream.Start()?;
    }
    let epoch = Instant::now();
    let mut peak = 0f32;
    let mut frames = 0usize;
    if silent {
        input::inject([144, 60, 74]);
    }
    while !console::DONE.load(std::sync::atomic::Ordering::Acquire) {
        if silent && epoch.elapsed().as_millis() >= 700 {
            break;
        }
        // SAFETY: auto-reset event and stream remain open on the same thread.
        if unsafe { WaitForSingleObject(wake.0, 2000) } != WAIT_OBJECT_0 {
            return Err("event wait failed".into());
        }
        // SAFETY: padding is read from the initialized render stream.
        let queued = unsafe { stream.GetCurrentPadding()? };
        if queued >= goal {
            continue;
        }
        let n = goal - queued;
        let out = &mut scratch[..n as usize];
        input::drain(e, t);
        for block in out.chunks_mut(128) {
            e.render(block);
        }
        frames += n as usize;
        for x in out.iter_mut().flatten() {
            if !x.is_finite() {
                return Err("nonfinite".into());
            }
            peak = peak.max(x.abs());
            *x = (*x * 0.48).clamp(-1., 1.);
        }
        // SAFETY: n is nonzero and <= capacity minus observed padding. Only this
        // thread writes. WASAPI grants n stereo float frames until ReleaseBuffer.
        // Copy bytes from the distinct live scratch slice, no alignment needed.
        // Device checks submit only silence. No buffer pointer escapes the pair.
        unsafe {
            let dst = render.GetBuffer(n)?;
            if !silent {
                std::ptr::copy_nonoverlapping(out.as_ptr().cast::<u8>(), dst, n as usize * 8);
            }
            render.ReleaseBuffer(
                n,
                if silent {
                    AUDCLNT_BUFFERFLAGS_SILENT.0 as u32
                } else {
                    0
                },
            )?;
        }
    }
    // SAFETY: single matching stop after successful start. No acquired buffer.
    unsafe {
        stream.Stop()?;
    }
    if silent && (frames == 0 || peak <= 0.) {
        return Err("Test sans rendu".into());
    }
    println!(
        "frames={frames} peak={peak} period={period} capacity={capacity} latency100ns={latency} lost={}",
        input::lost()
    );
    Ok(())
}
mod console;
mod input;
use std::time::Instant;
use windows::Win32::{
    Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0},
    System::Threading::*,
};
struct Event(HANDLE);
impl Drop for Event {
    fn drop(&mut self) {
        // SAFETY: sole owner of the valid CreateEventW handle after stream release.
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

include!("intro.inc");
