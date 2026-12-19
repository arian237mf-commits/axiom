const errors: Record<string, [string, string]> = {
  PAUSED: [
    "نخست بازگشت از وقفه را ثبت کنید.",
    "Return from your pause before resuming.",
  ],
  DISABLED: [
    "ثبت این مورد در تنظیمات غیرفعال است.",
    "Recording this field is disabled in settings.",
  ],
  CARD_DUPLICATE: [
    "کارت تکراری است. برای ویرایش، کارت موجود را انتخاب کنید.",
    "Duplicate card. Edit the existing entry or choose an import policy.",
  ],
  CARD_LINK: [
    "پیوند یکتا پیدا نشد. زبان، مهارت و منبع را بررسی کنید.",
    "Check the language, skill and source. Each reference must match exactly one record.",
  ],
  ASSESSMENT_LINK: [
    "برای آزمون دارای تمرین اصلاحی، موضوع تغییر نمی‌کند.",
    "This assessment has linked remediation. Record a separate exam for another topic.",
  ],
  MERGED: [
    "پیوندها به منبع نگه‌داشته‌شده منتقل شده‌اند.",
    "This duplicate has already been merged.",
  ],
  FOCUS_TIME: [
    "زمان تأییدشدهٔ تمرکز را بررسی کنید.",
    "Use Correct duration within the verified focus time.",
  ],
  SPLIT_CHANGED: [
    "یکی از کارها تغییر کرده است.",
    "The original or split task was edited. Reversal is unsafe.",
  ],
  SPLIT_LINKS: [
    "پیوندها تغییر کرده‌اند.",
    "Dependencies or knowledge links changed after splitting.",
  ],
  SPLIT_SCHEDULE: [
    "زمان پیشین دیگر آزاد نیست.",
    "A previous slot no longer fits. Resolve conflicts first.",
  ],
  SPLIT_EVIDENCE: [
    "کار انجام شده یا پیوند تازه وجود دارد.",
    "Recorded activity, a nested split or another reference prevents reversal.",
  ],
  SPLIT_HISTORY: ["اطلاعات تقسیم موجود نیست.", "No recoverable split history."],
  SPLIT_REVERSED: [
    "این تقسیم واگرد شده است.",
    "This part has already been recombined.",
  ],
  SERIES_CLOSED: ["تکرار پایان یافته است.", "This series has ended."],
  SERIES_EDIT: [
    "از مدیریت تکرار استفاده کنید.",
    "Use Manage recurrence to change this pattern.",
  ],
  SERIES_OVERLAP: [
    "بازه با تکرار دیگری همپوشانی دارد.",
    "Dates overlap another segment of this series.",
  ],
  SERIES_CONFLICT: [
    "حفظ کارهای آغازشده را انتخاب کنید.",
    "A started task or moved occurrence falls outside this pattern. Choose Keep started tasks to continue.",
  ],
  CALENDAR_LINK: [
    "پیوند را هنگام پیش‌نمایش تعیین کنید.",
    "Resolve missing calendar links during preview.",
  ],
  LANGUAGE: [
    "زبان و مهارت سازگار نیستند.",
    "Select a skill belonging to this language.",
  ],
  PROJECT: [
    "پروژه و کار سازگار نیستند.",
    "The task belongs to another project.",
  ],
  REVIEW_LIMIT: [
    "سقف مرور امروز پر شده است.",
    "Today's review limit has been reached.",
  ],
  LEGACY_RECEIPT: [
    "اثر درخواست قدیمی مشخص نیست. ابتدا تاریخچه را بررسی و فقط در صورت نیاز دستور تازه‌ای ثبت کنید.",
    "Legacy receipt has no payload digest. Inspect history before submitting a new request.",
  ],
  UNOWNED: [
    "فایل ناشناخته در محیط نمونه است. پیش از حذف آن را جابه‌جا کنید.",
    "Move unrecognized files out of the demo folder before removal.",
  ],
  CANCELLED: ["عملیات لغو شد.", "Operation cancelled."],
  TIMEOUT: ["مهلت عملیات پایان یافت.", "Timed out before completion."],
  BUSY: [
    "عملیات دیگری در حال اجرا است.",
    "Workspace busy. Wait for the current operation.",
  ],
  SPACE: [
    "فضای کافی برای پردازش امن نیست.",
    "Insufficient free space for safe staging.",
  ],
  WORKSPACE: [
    "این فایل برای محیط دیگری است.",
    "Backup belongs to a different workspace.",
  ],
  COUNTS: [
    "تعداد رکوردهای فایل با فهرست برابر نیست.",
    "Archive record counts do not match.",
  ],
  REQUEST_REUSED: [
    "شناسه درخواست قبلاً استفاده شده است.",
    "The request ID has already been used. Refresh and retry.",
  ],
  STALE: [
    "داده‌ها تغییر کرده‌اند. دوباره بارگیری و پیشنهاد را بازسازی کنید.",
    "Changes detected. Reload and regenerate the proposal.",
  ],
  CHANGE_REQUEST_REQUIRED: [
    "برای تغییر برنامه منتشرشده، درخواست تغییر ثبت کنید.",
    "Edit the draft and request a strategic change.",
  ],
  DURATION: [
    "مدت باید بیش از صفر و حداکثر یک روز باشد.",
    "Use a positive duration of at most one day.",
  ],
  ACTIVE: [
    "ابتدا جلسه جاری را پایان دهید.",
    "Finish the active session first.",
  ],
  UNKNOWN_CAPACITY: [
    "بازه آزاد روز یا ظرفیت هفتگی را مشخص کنید.",
    "Enter a free window or configure weekday capacity.",
  ],
  EVIDENCE: [
    "ارزیابی همین مفهوم و شاهد معتبر لازم است.",
    "Use a matching assessment and evidence.",
  ],
  OVERLAP: [
    "این بازه با یک رکورد موجود همپوشانی دارد.",
    "This interval overlaps an existing record.",
  ],
  CYCLE_DETECTED: ["این پیوند چرخه ایجاد می‌کند.", "The link creates a cycle."],
  TIMEZONE: ["نام منطقه زمانی IANA معتبر نیست.", "Use an IANA time zone."],
  WINDOW: [
    "پایان بازه باید بعد از شروع باشد.",
    "End time must follow start time.",
  ],
  ASSESSMENT: [
    "تاریخ و نمره خام و کل را بررسی کنید.",
    "Check the assessment date and both scores.",
  ],
  LESSON: [
    "آموخته و گام بعدی یا علت توقف را بنویسید.",
    "Enter a lesson and next action or reason to stop.",
  ],
  DATE: ["تاریخ را بررسی کنید.", "Check date values."],
  TIME: ["زمان را با ساعت و دقیقه مشخص کنید.", "Enter hours and minutes."],
  FUTURE: [
    "فعالیت آینده قابل ثبت نیست.",
    "An activity cannot be recorded in the future.",
  ],
  CONSTRAINT: [
    "فیلدهای الزامی، تکرار رکورد یا محدوده مقادیر را بررسی کنید.",
    "Check required fields, duplicates and value ranges.",
  ],
  YEAR: [
    "بازه برنامه باید دقیقاً دوازده ماه باشد.",
    "Choose an exact twelve-month period.",
  ],
  GOAL: ["حداقل یک هدف لازم است.", "Add at least one goal."],
  ALLOCATION: [
    "مجموع سهم‌ها باید ۱۰٬۰۰۰ باشد.",
    "Allocations must add up to 10,000.",
  ],
  CONFIRM_DONE: [
    "برای تکمیل از دکمه انجام شد استفاده کنید.",
    "Use the Complete button to finish a task.",
  ],
  DEPENDENCIES: [
    "رکوردهای مرتبط مانع حذف دائمی هستند.",
    "Linked records prevent permanent deletion.",
  ],
  ARCHIVE: ["بایگانی معتبر نیست.", "The archive is invalid."],
  DST_GAP: [
    "زمان انتخابی در منطقه مورد نظر وجود ندارد.",
    "This local time does not exist due to a clock change.",
  ],
  URL: ["نشانی معتبر وب لازم است.", "Use a valid HTTP or HTTPS URL."],
  REBASE: [
    "برنامه تغییر کرده است. اختلاف را دوباره بررسی کنید.",
    "The version or linked records changed. Review the difference again.",
  ],
  BLOCKED: [
    "پیش‌نیازها را تکمیل کنید.",
    "Complete the required prerequisites first.",
  ],
  HASH: ["صحت فایل تأیید نشد.", "The file hash does not match."],
  REASON: ["دلیل را وارد کنید.", "Provide a reason."],
  SCHEMA: ["ساختار فایل را بررسی کنید.", "Check the file schema."],
  METRIC: [
    "هدف و مبنا باید معلوم و متفاوت باشند.",
    "Baseline and target must be known and different.",
  ],
};
export function message(code: string, fa: boolean) {
  return (
    (errors[code] || ["عملیات انجام نشد.", "Operation failed."])[fa ? 0 : 1] +
    " · " +
    code
  );
}
