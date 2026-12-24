//! Keep Windows callbacks short. The audio worker owns all device discovery and playback.
use windows::Win32::{
    Foundation::PROPERTYKEY,
    Media::Audio::{
        eRender, EDataFlow, ERole, IMMDeviceEnumerator, IMMNotificationClient,
        IMMNotificationClient_Impl, MMDeviceEnumerator, DEVICE_STATE,
    },
    System::Com::{
        CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_ALL, COINIT_MULTITHREADED,
    },
};
use windows_core::{implement, Result, PCWSTR};

#[implement(IMMNotificationClient)]
struct Listener(Box<dyn Fn() + Send + Sync>);

impl IMMNotificationClient_Impl for Listener_Impl {
    fn OnDefaultDeviceChanged(&self, flow: EDataFlow, _: ERole, _: &PCWSTR) -> Result<()> {
        if flow == eRender {
            (self.0)();
        }
        Ok(())
    }

    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> {
        (self.0)();
        Ok(())
    }

    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> {
        (self.0)();
        Ok(())
    }

    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> {
        (self.0)();
        Ok(())
    }

    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> {
        Ok(())
    }
}

struct Subscription {
    enumerator: IMMDeviceEnumerator,
    listener: IMMNotificationClient,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        unsafe {
            let _ = self
                .enumerator
                .UnregisterEndpointNotificationCallback(&self.listener);
        }
    }
}

// Run on a dedicated worker so COM is initialized and released on the same thread.
pub fn listen(notify: impl Fn() + Send + Sync + 'static, run: impl FnOnce(bool)) {
    unsafe {
        let initialized = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let subscription = (|| -> Result<Subscription> {
            let enumerator: IMMDeviceEnumerator =
                CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let listener: IMMNotificationClient = Listener(Box::new(notify)).into();
            enumerator.RegisterEndpointNotificationCallback(&listener)?;
            Ok(Subscription {
                enumerator,
                listener,
            })
        })();
        run(subscription.is_ok());
        drop(subscription);
        if initialized {
            CoUninitialize();
        }
    }
}
