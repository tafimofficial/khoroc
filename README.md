# খরচ (Khoroch)

সম্পূর্ণ **Rust** দিয়ে তৈরি, **১০০% অফলাইন**, সুপারফাস্ট এবং ৬০ FPS স্মুথ দৈনন্দিন খরচের হিসাব রাখার Android অ্যাপ।

## মূল ফিচার
- **আজ**: আজকের মোট খরচ, এক নজরে `এ মাস` ও `এ বছর`-এর সামারি, এবং আজকের খরচের তালিকা।
- **হিসাব**: **দিন | মাস | বছর** ভিত্তিক হিসাব, ক্যালেন্ডার তারিখ পিকার, ক্যাটাগরি বার এবং ১২ মাসের বার চার্ট।
- **সেটিংস**: ডার্ক/লাইট থিম, বাংলা/English ভাষা, CSV এক্সপোর্ট (`Downloads/Khoroch/khoroch.csv`) এবং সব হিসাব রিসেট।
- **শুদ্ধ বাংলা রেন্ডারিং**: `rustybuzz` (HarfBuzz OpenType শেপিং) + `ab_glyph` partial-update GPU গ্লিফ অ্যাটলাস।
- **স্পষ্ট সংখ্যা**: বাংলা সংখ্যার (`০–৯`) জন্য **Google Noto Sans Bengali** এবং লেখার জন্য **Hind Siliguri**।
- **পূর্ণ প্রাইভেসি**: কোনো ইন্টারনেট বা অতিরিক্ত পারমিশন নেই (`0` permissions)। সব ডেটা ফোনেই নিরাপদভাবে সংরক্ষিত থাকে (`.bak` রোলিং ব্যাকআপ সহ)।

## ডাউনলোড
সর্বশেষ `Khoroch.apk` (`arm64-v8a`, Android 7.0+) ডাউনলোড করুন [Releases](https://github.com/tafimofficial/khoroc/releases) পেজ থেকে।

## বিল্ড করার নিয়ম
প্রয়োজন: Rust (`aarch64-linux-android` টার্গেট), `cargo-ndk`, Android SDK (`build-tools 35.0.0`, `platforms/android-35`, NDK), JDK 21, এবং Python 3।

```powershell
powershell -ExecutionPolicy Bypass -File .\build_apk.ps1 -Abi arm64-v8a
```

সাইনড APK তৈরি হবে `dist\Khoroch.apk`-এ।
