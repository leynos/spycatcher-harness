harness-error-invalid-config = תצורה לא תקינה: { $message }
harness-error-cassette-not-found = הקלטת לא נמצאה: { $cassette_name }
harness-error-request-mismatch = אי-התאמה בבקשה באינטראקציה { $interaction_id }: צפוי { $expected_hash }, נצפה { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = קלטת לא תקינה: { $message }
harness-error-unsupported-cassette-format-version = גרסת פורמט הקלטת { $found } אינה נתמכת; הגרסה הנתמכת היא { $supported }
harness-error-upstream-request-failed = הבקשה לשירות ה-upstream נכשלה: { $source }
harness-error-mode-not-yet-implemented = המצב טרם מומש: { $mode }
harness-error-io = שגיאת קלט/פלט: { $source }

cli-about = רתמת הקלטה וניגון חוזר דטרמיניסטית לבדיקות API של LLM
cli-long_about =
    רתמת הקלטה וניגון חוזר דטרמיניסטית לבדיקות API של LLM.
    הכלי { $binary } מקליט לקלטות את התעבורה מול ה-API של LLM בשירות ה-upstream,
    מנגן מחדש את תגובות הקלטות לצורך בדיקות הדירות, ומאמת את שלמות הקלטות
    לפני השימוש בהן באוטומציה.
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    קדימות התצורה: CLI > env > קובצי תצורה > ברירות מחדל.
    ברירות המחדל של פקודות המשנה ממוזגות ממרחב השמות `cmds`.
    דוגמה:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    קידומת משתני הסביבה: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    מפתחות מקוננים משתמשים בקו תחתון כפול, למשל
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL.

cli-record-about = תיווך בקשות לשירות ה-upstream והקלטת אינטראקציות.
cli-replay-about = ניגון חוזר של אינטראקציות מקלטת.
cli-verify-about = אימות שלמות הקלטת והתצורה.

clap-error-missing-argument = חסר ארגומנט נדרש: { $argument }
clap-error-unknown-argument = ארגומנט לא מוכר: { $argument }
clap-error-invalid-value = ערך לא תקין { $value } עבור { $argument }; ערכים תקפים: { $valid_values }
clap-error-invalid-subcommand = פקודת משנה לא תקינה { $subcommand }; פקודות משנה תקפות: { $valid_subcommands }
clap-error-missing-subcommand = חסרה פקודת משנה נדרשת; פקודות משנה תקפות: { $valid_subcommands }
clap-error-no-equals = צפוי `=` בין { $argument } לבין { $value }
clap-error-too-many-values = יותר מדי ערכים עבור { $argument }; צפוי { $expected }, התקבל { $actual }
clap-error-too-few-values = מעט מדי ערכים עבור { $argument }; צפוי לפחות { $min }, התקבל { $actual }
clap-error-value-validation = ערך לא תקין { $value } עבור { $argument }
clap-error-argument-conflict = התנגשות ארגומנטים שבה מעורב { $argument }
clap-error-invalid-utf8 = קידוד UTF-8 לא תקין בארגומנט { $argument }
clap-error-io = שגיאת קלט/פלט בעת קריאת הארגומנט { $argument }
clap-error-format = פורמט שורת פקודה לא תקין ליד { $argument }
