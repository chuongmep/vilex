// Text of the settings window in both languages. settings.js reads it, and every key must exist in both.

// global variable, used by settings.js
const TEXT = {
  vi: {
    // text of the elements with data-text
    // the names in English are those on the screens of macOS
    guideOpen: 'Bấm nút trắng bên dưới, chọn System & App Protection Override.',
    guideAdd: 'Bấm dấu +, chọn Vilex, rồi bấm Override System Protections.',
    guideReview: 'Bấm OK ở từng mục, cuộn để thấy hết.',
    guideConfirm: 'Bấm Allow System & App Protection Override, nhập mật khẩu máy.',
    guideWhy:
      'Quyền này rất rộng, nhưng Vilex chỉ dùng để gõ, không xem ảnh hay lịch sử web của bạn.',
    tabTyping: 'Cách gõ',
    tabShorthand: 'Gõ tắt',
    tabWords: 'Từ đã đổi',
    method: 'Kiểu gõ',
    guess: 'Đoán dấu còn thiếu',
    switchKey: 'Phím đổi từ',
    switchKeyDetail: 'Chạm nhanh để đổi từ vừa đoán sai',
    shortcut: 'Bật tắt tiếng Việt',
    toneStyle: 'Vị trí dấu thanh',
    toneStyleDetail: 'Chỉ khác nhau ở các vần oa, oe, uy',
    login: 'Mở cùng máy',
    loginDetail: 'Bật máy lên là gõ được ngay',
    add: 'Thêm',

    // window buttons
    minimize: 'Thu xuống thanh tác vụ',
    close: 'Đóng cửa sổ, Vilex vẫn chạy',
    pause: 'Tạm dừng, dùng bộ gõ của máy',
    resume: 'Gõ lại bằng Vilex',
    expand: 'Chỉnh cách gõ',
    collapse: 'Thu nhỏ',

    // main switch
    power: 'Gõ tiếng Việt',
    stateOn: 'Đang gõ tiếng Việt',
    stateOff: 'Đang gõ tiếng Anh',
    statePaused: 'Đang tạm dừng',
    hintOn: keys => `Bấm phím này${keys && ` hoặc nhấn ${keys}`} để gõ tiếng Anh.`,
    hintOff: keys => `Bấm phím này${keys && ` hoặc nhấn ${keys}`} để gõ tiếng Việt.`,
    hintPaused: 'Mọi phím đi thẳng tới bộ gõ của máy.',
    allow: 'Cho phép Vilex nhận phím',
    openPermission: 'Mở trang cấp quyền',
    stateGuide: 'Cấp quyền để gõ',
    hintAllow: 'macOS cần bạn cho phép một lần, rồi gõ được ngay.',

    // the Typing tab
    tryBox: 'Ô gõ thử',
    placeholder: {
      mix: 'tooi ddang hocj, hoặc to6i d9ang hoc5',
      telex: 'tooi ddang hocj',
      vni: 'to6i d9ang hoc5',
      english: 'hello world',
    },
    methodDetail: {
      mix: 'Cả Telex, VNI và tiếng Anh',
      telex: 'Dấu gõ bằng chữ, số vẫn là số',
      vni: 'Dấu gõ bằng số, chữ vẫn là chữ',
      english: 'Phím nào ra chữ đó',
    },
    guessOn: 'Gõ toi di hoc ra tôi đi học, đôi khi đoán sai',
    guessOff: 'Chỉ ra dấu bạn đã gõ. Bật nếu hay gõ không dấu',
    noShortcut: 'Không dùng',
    shortcutDetail: 'Bấm vào phím bên cạnh để đổi',
    pressShortcut: 'Nhấn phím mới',
    pressShortcutDetail: 'Esc để thôi, Backspace để không dùng phím',
    shortcutTaken: 'Phím này đã có việc khác, hãy thử Alt+Z',
    typingHint: {
      linux: 'Thêm Tiếng Việt (Vilex) trong cài đặt bàn phím rồi chọn nó.',
    },

    // the Shorthand tab
    shortField: 'Từ ngắn',
    longField: 'Viết thành',
    shortExample: 'vn',
    longExample: 'Việt Nam',
    shorthandHint: key => `Gõ từ ngắn rồi dấu cách. Chạm ${key} để lấy lại từ ngắn.`,
    noShorthand: 'Chưa có từ nào. Thử đặt vn thành Việt Nam rồi gõ vn và dấu cách.',
    badShorthand: 'Từ ngắn chỉ gồm chữ và số, viết liền. Hai ô đều phải có chữ.',
    remove: 'Xóa',
    removeWord: word => 'Xóa từ ' + word,

    // the Changed words tab
    wordsHint: 'Vilex nhớ các từ này và lần sau ra đúng ngay.',
    noWords: key => `Chưa có từ nào. Chạm ${key} để đổi một từ, Vilex sẽ nhớ và ghi ở đây.`,
    typed: word => 'gõ ' + word,
    forget: 'Quên',
    forgetWord: word => 'Quên từ ' + word,
    forgetAll: 'Quên hết',
    confirmForgetAll: 'Bấm lần nữa để quên hết',

    version: version => `Vilex ${version}`,
    update: {
      idle: 'Cập nhật',
      checking: 'Đang xem bản mới',
      latest: 'Đã là bản mới nhất',
      installing: 'Đang cài, sẽ tự mở lại',
      offline: 'Chưa có mạng, thử lại',
      none: 'Chưa có bản nào',
      failed: 'Chưa cài được, thử lại',
    },
    closingHint: {
      windows: 'Đóng cửa sổ này, Vilex vẫn chạy ở khay cạnh đồng hồ.',
      macos: 'Đóng cửa sổ này, Vilex vẫn chạy trên thanh trình đơn.',
      linux: 'Đóng cửa sổ này, Vilex vẫn gõ bình thường.',
    },
    disconnected: 'Cửa sổ này đã mất kết nối. Hãy đóng lại rồi mở lại từ biểu tượng Vilex.',
    replaced: 'Vilex đã mở ở một cửa sổ mới. Bạn đóng cửa sổ này được rồi.',
  },
  en: {
    // text of the elements with data-text
    guideOpen: 'Click the white button below, then System & App Protection Override.',
    guideAdd: 'Click +, choose Vilex, then click Override System Protections.',
    guideReview: 'Click OK beside every item. Scroll to see them all.',
    guideConfirm: 'Click Allow System & App Protection Override and enter your Mac password.',
    guideWhy:
      'This permission is very broad, but Vilex only uses it for typing. It does not look at your photos or web history.',
    tabTyping: 'Typing',
    tabShorthand: 'Shorthand',
    tabWords: 'Changed words',
    method: 'Input method',
    guess: 'Guess missing marks',
    switchKey: 'Switch key',
    switchKeyDetail: 'Tap it to change a wrong guess',
    shortcut: 'Vietnamese on or off',
    toneStyle: 'Tone mark position',
    toneStyleDetail: 'Only differs in oa, oe and uy',
    login: 'Open at login',
    loginDetail: 'Ready to type as soon as the computer starts',
    add: 'Add',

    // window buttons
    minimize: 'Minimize',
    close: 'Close window, Vilex keeps running',
    pause: 'Pause, use the system input',
    resume: 'Type with Vilex again',
    expand: 'Typing settings',
    collapse: 'Collapse',

    // main switch
    power: 'Type Vietnamese',
    stateOn: 'Typing Vietnamese',
    stateOff: 'Typing English',
    statePaused: 'Paused',
    hintOn: keys => `Click this key${keys && ` or press ${keys}`} for English.`,
    hintOff: keys => `Click this key${keys && ` or press ${keys}`} for Vietnamese.`,
    hintPaused: 'Every key goes straight to the system input.',
    allow: 'Let Vilex receive keys',
    openPermission: 'Open the permission page',
    stateGuide: 'Allow Vilex to type',
    hintAllow: 'macOS needs your permission once, then you can type.',

    // the Typing tab
    tryBox: 'Try typing here',
    placeholder: {
      mix: 'tooi ddang hocj, or to6i d9ang hoc5',
      telex: 'tooi ddang hocj',
      vni: 'to6i d9ang hoc5',
      english: 'hello world',
    },
    methodDetail: {
      mix: 'Telex, VNI and English',
      telex: 'Letters add marks, digits stay',
      vni: 'Digits add marks, letters stay',
      english: 'Keys stay as typed',
    },
    guessOn: 'toi di hoc gives tôi đi học, with some wrong guesses',
    guessOff: 'Only the marks you type. Turn on to type without marks',
    noShortcut: 'None',
    shortcutDetail: 'Click the key to change it',
    pressShortcut: 'Press new keys',
    pressShortcutDetail: 'Esc to cancel, Backspace for no shortcut',
    shortcutTaken: 'These keys already do something else, try Alt+Z',
    typingHint: {
      linux: 'Add Vietnamese (Vilex) in your keyboard settings, then select it.',
    },

    // the Shorthand tab
    shortField: 'Short word',
    longField: 'Becomes',
    shortExample: 'vn',
    longExample: 'Việt Nam',
    shorthandHint: key => `Type the short word, then a space. Tap ${key} to get it back.`,
    noShorthand: 'No words yet. Turn vn into Việt Nam, then type vn and a space.',
    badShorthand: 'The short word needs letters and digits only. Fill in both boxes.',
    remove: 'Remove',
    removeWord: word => 'Remove ' + word,

    // the Changed words tab
    wordsHint: 'Vilex remembers these words and gets them right next time.',
    noWords: key =>
      `No words yet. When you tap ${key} to change a word, Vilex remembers it and lists it here.`,
    typed: word => 'typed ' + word,
    forget: 'Forget',
    forgetWord: word => 'Forget ' + word,
    forgetAll: 'Forget all',
    confirmForgetAll: 'Click again to forget all',

    version: version => `Vilex ${version}`,
    update: {
      idle: 'Update',
      checking: 'Checking',
      latest: 'Latest version',
      installing: 'Installing',
      offline: 'Offline, try again',
      none: 'No release yet',
      failed: 'Failed, try again',
    },
    closingHint: {
      windows: 'Close this window and Vilex keeps running in the tray.',
      macos: 'Close this window and Vilex keeps running in the menu bar.',
      linux: 'Close this window and Vilex keeps working.',
    },
    disconnected: 'This window lost its connection. Close it and open Vilex again from its icon.',
    replaced: 'Vilex is open in a newer window. You can close this one.',
  },
};
