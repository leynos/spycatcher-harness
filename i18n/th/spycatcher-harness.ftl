harness-error-invalid-config = การตั้งค่าไม่ถูกต้อง: { $message }
harness-error-cassette-not-found = ไม่พบคาสเซ็ต: { $cassette_name }
harness-error-request-mismatch = คำขอไม่ตรงกันที่การโต้ตอบ { $interaction_id }: คาดว่าเป็น { $expected_hash } แต่พบ { $observed_hash }; { $diff_summary }
harness-error-invalid-cassette = คาสเซ็ตไม่ถูกต้อง: { $message }
harness-error-unsupported-cassette-format-version = ไม่รองรับเวอร์ชันรูปแบบคาสเซ็ต { $found }; เวอร์ชันที่รองรับคือ { $supported }
harness-error-upstream-request-failed = คำขอไปยังอัปสตรีมล้มเหลว: { $source }
harness-error-mode-not-yet-implemented = ยังไม่ได้พัฒนาโหมดนี้: { $mode }
harness-error-io = ข้อผิดพลาดรับส่งข้อมูล: { $source }

cli-about = ฮาร์เนสบันทึก/เล่นซ้ำที่ให้ผลลัพธ์แน่นอนสำหรับการทดสอบ LLM API
cli-long_about =
    ฮาร์เนสบันทึก/เล่นซ้ำที่ให้ผลลัพธ์แน่นอนสำหรับการทดสอบ LLM API
    { $binary } บันทึกทราฟฟิก LLM API ของอัปสตรีมลงในคาสเซ็ต
    เล่นซ้ำการตอบกลับจากคาสเซ็ตเพื่อให้การทดสอบทำซ้ำได้
    และตรวจสอบความสมบูรณ์ของคาสเซ็ตก่อนนำคาสเซ็ตไปใช้ในระบบอัตโนมัติ
cli-usage = { $binary } <COMMAND>
cli-version = { $version }
cli-after_long_help =
    ลำดับความสำคัญของการตั้งค่า: CLI > env > ไฟล์ตั้งค่า > ค่าเริ่มต้น
    ค่าเริ่มต้นของคำสั่งย่อยจะผสานมาจากเนมสเปซ `cmds`
    ตัวอย่าง:
      { "[" }cmds.record{ "]" }
      cassette_name = "session_a"
      { "[" }cmds.record.upstream{ "]" }
      kind = "openrouter"
      base_url = "https://openrouter.ai/api/v1"
      api_key_env = "OPENROUTER_API_KEY"
    คำนำหน้าตัวแปรสภาพแวดล้อม: SPYCATCHER_HARNESS_CMDS_<SUBCOMMAND>_...
    คีย์ที่ซ้อนกันใช้ขีดล่างสองตัว เช่น
    SPYCATCHER_HARNESS_CMDS_RECORD_UPSTREAM__BASE_URL

cli-record-about = ส่งต่อคำขอผ่านพร็อกซีไปยังอัปสตรีมและบันทึกการโต้ตอบ
cli-replay-about = เล่นซ้ำการโต้ตอบจากคาสเซ็ต
cli-verify-about = ตรวจสอบความสมบูรณ์ของคาสเซ็ตและการตั้งค่า

clap-error-missing-argument = ขาดอาร์กิวเมนต์ที่จำเป็น: { $argument }
clap-error-unknown-argument = อาร์กิวเมนต์ที่ไม่รู้จัก: { $argument }
clap-error-invalid-value = ค่า { $value } ไม่ถูกต้องสำหรับ { $argument }; ค่าที่ใช้ได้: { $valid_values }
clap-error-invalid-subcommand = คำสั่งย่อย { $subcommand } ไม่ถูกต้อง; คำสั่งย่อยที่ใช้ได้: { $valid_subcommands }
clap-error-missing-subcommand = ขาดคำสั่งย่อยที่จำเป็น; คำสั่งย่อยที่ใช้ได้: { $valid_subcommands }
clap-error-no-equals = ต้องมี `=` ระหว่าง { $argument } กับ { $value }
clap-error-too-many-values = ค่าสำหรับ { $argument } มีมากเกินไป; คาดว่าเป็น { $expected } แต่ได้รับ { $actual }
clap-error-too-few-values = ค่าสำหรับ { $argument } มีน้อยเกินไป; คาดว่าเป็นอย่างน้อย { $min } แต่ได้รับ { $actual }
clap-error-value-validation = ค่า { $value } ไม่ถูกต้องสำหรับ { $argument }
clap-error-argument-conflict = อาร์กิวเมนต์ขัดแย้งกันโดยเกี่ยวข้องกับ { $argument }
clap-error-invalid-utf8 = UTF-8 ไม่ถูกต้องใน { $argument }
clap-error-io = ข้อผิดพลาดรับส่งข้อมูลขณะอ่าน { $argument }
clap-error-format = รูปแบบบรรทัดคำสั่งไม่ถูกต้องใกล้ { $argument }
