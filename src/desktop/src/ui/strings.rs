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
 Fighter=>("Fighter","مبارز"), Mage=>("Mage","جادوگر"), Marksman=>("Marksman","تیرانداز"),
 Tank=>("Tank","تانک"), Assassin=>("Assassin","قاتل"), MatchSample=>("Match sample","نمونهٔ بازی‌ها"),
 Add=>("Add pick","انتخاب"), Revert=>("Undo","واگرد"),
 BoardTitle=>("Team draft","ترکیب تیم‌ها"), Avail=>("Available","آزاد"),Taken=>("Picked","انتخاب شده"),
 Current=>("Current","فعلی"), Top=>("Top","بالا"),Jungle=>("Jungle","جنگل"),Mid=>("Mid","وسط"),
 Bottom=>("Bot","پایین"),Support=>("Support","پشتیبان"),
 Replace=>("Replace","جایگزینی"),Search=>("Type to filter","برای جستجو تایپ کن"),Previous=>("Prev","قبلی"),Next=>("Next","بعدی"),
 NoHits=>("No matches","نتیجه‌ای نیست"),
 Title=>("Draft Lab","آزمایشگاه درفت"),
 Blue=>("Blue team","تیم آبی"), Red=>("Red team","تیم قرمز"),
 PlayBlue=>("Playing Blue","بازی در تیم آبی"),PlayRed=>("Playing Red","بازی در تیم قرمز"),
 Unknown=>("Empty slot","جای خالی"),ResetDemo=>("Reset","بازنشانی"),Unset=>("Remove pick","حذف انتخاب"), ClearAll=>("Clear","پاک کردن"),
 Toggle=>("فارسی","English"), Full=>("Full view","نمای کامل"),Compact=>("Compact","نمای فشرده"),
 Picks=>("Suggested picks","انتخاب‌های پیشنهادی"),
 Empty=>("No candidates left in this pool.","قهرمانی در این فهرست باقی نمانده است."),
 Reason=>("Role play rate","نرخ انتخاب در نقش"),Risk=>("Team fit","ترکیب تیم"),
 Missing=>("Adds a new class","یک کلاس تازه به تیم اضافه می‌کند"),
 Overlap=>("Class already on this team","این کلاس در تیم هست"),
 Games=>("matches","بازی"), Observed=>("role picks","انتخاب در نقش"),
 Offline=>("Offline  ·  Role play rates","آفلاین  ·  نرخ انتخاب در نقش"),
 Choose=>("Choose a champion","انتخاب قهرمان"),Back=>("Cancel","انصراف"),
 Duplicate=>("Already picked. Choose another champion.","این قهرمان قبلاً انتخاب شده است."),
}
