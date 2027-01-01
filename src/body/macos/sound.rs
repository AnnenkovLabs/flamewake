use super::*;
use objc2::{DefinedClass, define_class, msg_send, runtime::{NSObject, NSObjectProtocol, ProtocolObject}};
use objc2_core_media::CMSampleBuffer;
use std::sync::mpsc;

type AudioCallback = Box<dyn FnMut(&[f32]) + Send>;

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "FlamewakeSoundOutput"]
    #[ivars = Mutex<Option<AudioCallback>>]
    struct AudioOutput;

    unsafe impl NSObjectProtocol for AudioOutput {}

    unsafe impl SCStreamOutput for AudioOutput {
        #[unsafe(method(stream:didOutputSampleBuffer:ofType:))]
        fn audio(&self, _: &SCStream, sample: &CMSampleBuffer, kind: SCStreamOutputType) {
            if kind != SCStreamOutputType::Audio { return; }
            unsafe {
                let Some(buffer) = sample.data_buffer() else { return };
                let mut samples = vec![0f32; buffer.data_length() / size_of::<f32>()];
                if buffer.copy_data_bytes(0, size_of_val(samples.as_slice()), NonNull::new(samples.as_mut_ptr()).unwrap().cast()) == 0
                    && let Some(callback) = self.ivars().lock().unwrap().as_mut() {
                    callback(&samples);
                }
            }
        }
    }
);

pub struct Sound {
    stream: Retained<SCStream>,
    output: Retained<AudioOutput>,
}

impl Sound {
    pub fn open(on_audio: impl FnMut(&[f32]) + Send + 'static) -> Result<Self, String> {
        let error = "Could not capture system audio.";
        let deadline = Instant::now() + Duration::from_secs(5);
        unsafe {
            let (tx, rx) = mpsc::channel();
            let content = RcBlock::new(move |content: *mut SCShareableContent, _: *mut NSError| {
                let display = content.as_ref().and_then(|c| c.displays().iter().find(|d| d.displayID() == CGMainDisplayID()));
                let _ = tx.send(display);
            });
            SCShareableContent::getShareableContentWithCompletionHandler(&content);
            let display = rx.recv_timeout(deadline.saturating_duration_since(Instant::now())).ok().flatten().ok_or(error)?;
            let filter = SCContentFilter::initWithDisplay_excludingWindows(SCContentFilter::alloc(), &display, &NSArray::new());
            let config = SCStreamConfiguration::new();
            config.setWidth(2);
            config.setHeight(2);
            config.setCapturesAudio(true);
            config.setExcludesCurrentProcessAudio(true);
            config.setSampleRate(16000);
            config.setChannelCount(1);
            let stream = SCStream::initWithFilter_configuration_delegate(SCStream::alloc(), &filter, &config, None);
            let output: Retained<AudioOutput> = msg_send![super(AudioOutput::alloc().set_ivars(Mutex::new(Some(Box::new(on_audio))))), init];
            let queue = DispatchQueue::new("Flamewake.Sound", None);
            stream.addStreamOutput_type_sampleHandlerQueue_error(ProtocolObject::from_ref(&*output), SCStreamOutputType::Audio, Some(&queue))
                .map_err(|_| error)?;
            let sound = Self { stream, output };
            let (tx, rx) = mpsc::channel();
            let stream = sound.stream.clone();
            let started = RcBlock::new(move |err: *mut NSError| {
                if tx.send(err.is_null()).is_err() && err.is_null() { stream.stopCaptureWithCompletionHandler(None); }
            });
            sound.stream.startCaptureWithCompletionHandler(Some(&started));
            let started = rx.recv_timeout(deadline.saturating_duration_since(Instant::now()));
            drop(rx);
            if started != Ok(true) { return Err(error.into()); }
            Ok(sound)
        }
    }
}

impl Drop for Sound {
    fn drop(&mut self) {
        self.output.ivars().lock().unwrap().take();
        unsafe {
            let _ = self.stream.removeStreamOutput_type_error(ProtocolObject::from_ref(&*self.output), SCStreamOutputType::Audio);
            self.stream.stopCaptureWithCompletionHandler(None);
        }
    }
}
