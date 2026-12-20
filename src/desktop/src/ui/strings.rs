macro_rules! catalog {
    ($($id:ident => ($en:literal,$fa:literal)),* $(,)?)=>{
        #[derive(Clone,Copy)]
        pub enum Label { $($id),* }
        impl Label {
            pub fn get(self,persian:bool)->&'static str {
                let (en,fa)=match self {$(Self::$id=>($en,$fa)),*};
                if persian {fa} else {en}
            }
        }
    }
}
catalog! {
 Add=>("Add pick","انتخاب"), Revert=>("Undo","واگرد"),
 BoardTitle=>("Team draft","ترکیب تیم‌ها"), Avail=>("Available","آزاد"),Taken=>("Picked","انتخاب شده"),
 Current=>("Current","فعلی"), Pool=>("ADC","تیرانداز"),
 Title=>("Draft Lab","آزمایشگاه درفت"),
 Blue=>("Blue team","تیم آبی"), Red=>("Red team","تیم قرمز"),
 PlayBlue=>("Playing Blue","بازی در تیم آبی"),PlayRed=>("Playing Red","بازی در تیم قرمز"),
 Unknown=>("Empty slot","جای خالی"),ResetDemo=>("Reset","بازنشانی"),Unset=>("Remove pick","حذف انتخاب"), ClearAll=>("Clear","پاک کردن"),
 Toggle=>("فارسی","English"), Full=>("Full view","نمای کامل"),Compact=>("Compact","نمای فشرده"),
 Picks=>("Suggested picks","انتخاب‌های پیشنهادی"),
 Empty=>("No candidates left in this pool.","قهرمانی در این فهرست باقی نمانده است."),
 Reason=>("Why it fits","دلیل انتخاب"),Risk=>("Watch out","نکتهٔ احتیاط"),
 Protected=>("Your team can protect a ranged pick.","تیمت از یک انتخاب دوربرد حمایت می‌کند."),
 Neutral=>("A possible fit from your practice pool.","گزینه‌ای مناسب برای فهرست تمرینی."),
 Threat=>("Watch for an enemy dive.","مراقب ورود مستقیم تیم حریف باش."),
 Uncertain=>("Unknown picks could change your options.","انتخاب‌های نامشخص ممکن است نتیجه را تغییر دهند."),
 Offline=>("Offline practice  ·  Synthetic data","تمرین آفلاین  ·  دادهٔ ساختگی"),
 Choose=>("Choose a champion","انتخاب قهرمان"),Back=>("Cancel","انصراف"),
 Duplicate=>("Already picked. Choose another champion.","این قهرمان قبلاً انتخاب شده است."),
}
