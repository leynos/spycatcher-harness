harness-error-invalid-config = إعدادات غير صالحة: { $message }
harness-error-cassette-not-found = ملف الكاسيت غير موجود: { $cassette_name }
harness-error-request-mismatch = عدم تطابق الطلب عند التفاعل { $interaction_id }: المتوقع { $expected_hash }، والمرصود { $observed_hash }؛ { $diff_summary }
harness-error-invalid-cassette = ملف كاسيت غير صالح: { $message }
harness-error-unsupported-cassette-format-version = إصدار تنسيق الكاسيت { $found } غير مدعوم؛ الإصدار المدعوم هو { $supported }
harness-error-upstream-request-failed = فشل الطلب إلى الخادم الأصلي: { $source }
harness-error-mode-not-yet-implemented = الوضع غير منفَّذ بعد: { $mode }
harness-error-io = خطأ إدخال/إخراج: { $source }

cli-about = أداة اختبار حتمية تعتمد التسجيل وإعادة العرض لواجهات API الخاصة بـ LLM
cli-long_about =
    أداة اختبار حتمية تعتمد التسجيل وإعادة العرض لواجهات API الخاصة بـ LLM.
    يسجّل { $binary } حركة بيانات واجهات API الخاصة بـ LLM مع الخادم الأصلي في ملفات الكاسيت،
    ويعيد عرض الاستجابات من ملفات الكاسيت لإجراء اختبارات قابلة للتكرار، ويتحقق من سلامة
    ملفات الكاسيت قبل استخدامها في الأتمتة.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    أولوية الإعدادات: CLI > env > ملفات الإعدادات > القيم الافتراضية.
    تُدمج القيم الافتراضية للأوامر الفرعية من مساحة الاسم `cmds`.
    مثال:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    بادئة متغيرات البيئة: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    تستخدم المفاتيح المتداخلة شرطتين سفليتين متتاليتين، مثلًا:
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = تمرير الطلبات عبر وكيل إلى الخادم الأصلي وتسجيل التفاعلات.
cli-replay-about = إعادة عرض التفاعلات من ملف كاسيت.
cli-verify-about = التحقق من سلامة ملف الكاسيت والإعدادات.

clap-error-missing-argument = مُعامل مطلوب مفقود: { $argument }
clap-error-unknown-argument = مُعامل غير معروف: { $argument }
clap-error-invalid-value = قيمة غير صالحة { $value } للمُعامل { $argument }؛ القيم الصالحة: { $valid_values }
clap-error-invalid-subcommand = أمر فرعي غير صالح { $subcommand }؛ الأوامر الفرعية الصالحة: { $valid_subcommands }
clap-error-missing-subcommand = أمر فرعي مطلوب مفقود؛ الأوامر الفرعية الصالحة: { $valid_subcommands }
clap-error-no-equals = يُتوقَّع وجود `=` بين { $argument } و{ $value }
clap-error-too-many-values = قيم أكثر من اللازم للمُعامل { $argument }؛ المتوقع { $expected }، والوارد { $actual }
clap-error-too-few-values = قيم أقل من اللازم للمُعامل { $argument }؛ المتوقع { $min } على الأقل، والوارد { $actual }
clap-error-value-validation = قيمة غير صالحة { $value } للمُعامل { $argument }
clap-error-argument-conflict = تعارض في المُعاملات يشمل { $argument }
clap-error-invalid-utf8 = ترميز UTF-8 غير صالح في { $argument }
clap-error-io = خطأ إدخال/إخراج أثناء قراءة { $argument }
clap-error-format = تنسيق سطر أوامر غير صالح قرب { $argument }
