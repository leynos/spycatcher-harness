harness-error-invalid-config = अमान्य विन्यास: { $message }
harness-error-cassette-not-found = कैसेट नहीं मिला: { $cassette_name }
harness-error-request-mismatch = इंटरैक्शन { $interaction_id } पर अनुरोध बेमेल: अपेक्षित { $expected_hash }, प्रेक्षित { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = अमान्य कैसेट: { $message }
harness-error-unsupported-cassette-format-version = असमर्थित कैसेट प्रारूप संस्करण { $found }; समर्थित संस्करण { $supported } है
harness-error-upstream-request-failed = अपस्ट्रीम अनुरोध विफल रहा: { $source }
harness-error-mode-not-yet-implemented = मोड अभी तक कार्यान्वित नहीं हुआ है: { $mode }
harness-error-io = इनपुट/आउटपुट त्रुटि: { $source }

cli-about = LLM API परीक्षण के लिए नियतात्मक रिकॉर्ड/रीप्ले हार्नेस
cli-long_about =
    LLM API परीक्षण के लिए नियतात्मक रिकॉर्ड/रीप्ले हार्नेस।
    { $binary } अपस्ट्रीम LLM API ट्रैफ़िक को कैसेट में रिकॉर्ड करता है, दोहराने योग्य
    परीक्षणों के लिए कैसेट की अनुक्रियाओं को रीप्ले करता है, और स्वचालन में उन
    कैसेट के उपयोग से पहले उनकी अखंडता सत्यापित करता है।
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    विन्यास वरीयता: CLI > env > विन्यास फ़ाइलें > डिफ़ॉल्ट मान।
    उपआदेशों के डिफ़ॉल्ट मान `cmds` नेमस्पेस से मर्ज किए जाते हैं।
    उदाहरण:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    परिवेश उपसर्ग: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    नेस्टेड कुंजियों में दोहरे अंडरस्कोर का उपयोग होता है, उदाहरणार्थ
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL।

cli-record-about = अपस्ट्रीम को प्रॉक्सी करें और इंटरैक्शन रिकॉर्ड करें।
cli-replay-about = कैसेट से इंटरैक्शन रीप्ले करें।
cli-verify-about = कैसेट और विन्यास की अखंडता सत्यापित करें।

clap-error-missing-argument = आवश्यक तर्क अनुपस्थित है: { $argument }
clap-error-unknown-argument = अज्ञात तर्क: { $argument }
clap-error-invalid-value = { $argument } के लिए अमान्य मान { $value }; मान्य मान: { $valid_values }
clap-error-invalid-subcommand = अमान्य उपआदेश { $subcommand }; मान्य उपआदेश: { $valid_subcommands }
clap-error-missing-subcommand = आवश्यक उपआदेश अनुपस्थित है; मान्य उपआदेश: { $valid_subcommands }
clap-error-no-equals = { $argument } और { $value } के बीच `=` अपेक्षित है
clap-error-too-many-values = { $argument } के लिए बहुत अधिक मान; अपेक्षित { $expected }, प्राप्त { $actual }
clap-error-too-few-values = { $argument } के लिए बहुत कम मान; अपेक्षित कम से कम { $min }, प्राप्त { $actual }
clap-error-value-validation = { $argument } के लिए अमान्य मान { $value }
clap-error-argument-conflict = { $argument } से जुड़ा तर्क टकराव
clap-error-invalid-utf8 = { $argument } में अमान्य UTF-8
clap-error-io = { $argument } पढ़ते समय इनपुट/आउटपुट त्रुटि
clap-error-format = { $argument } के निकट अमान्य कमांड लाइन प्रारूप
