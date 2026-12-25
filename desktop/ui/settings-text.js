// Text of the settings window in both languages. settings.js reads it, and every key must exist in both.

// global variable, used by settings.js
const TEXT = {
  vi: {
    // text of the elements with data-text
    allow: 'Cho phép Vilex nhận phím',
    tabTyping: 'Cách gõ',
    tabWords: 'Từ đã đổi',
    method: 'Kiểu gõ',
    guess: 'Đoán dấu còn thiếu',
    switchKey: 'Phím đổi từ',
    switchKeyDetail: 'Chạm nhanh để đổi từ vừa đoán sai',
    toneStyle: 'Vị trí dấu thanh',
    toneStyleDetail: 'Chỉ khác nhau ở các vần oa, oe, uy',
    login: 'Mở cùng máy',
    loginDetail: 'Bật máy lên là gõ được ngay',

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
    hintOn: 'Bấm phím này hoặc nhấn Ctrl+Shift để gõ tiếng Anh.',
    hintOff: 'Bấm phím này hoặc nhấn Ctrl+Shift để gõ tiếng Việt.',
    hintPaused: 'Mọi phím đi thẳng tới bộ gõ của máy.',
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
    typingHint: {
      windows: 'Gõ như ở mọi ứng dụng khác. Chữ V màu đỏ nằm ở khay, cạnh đồng hồ.',
      macos: 'Gõ như ở mọi ứng dụng khác. Chữ V nằm trên thanh trình đơn.',
      linux: 'Thêm Tiếng Việt (Vilex) trong cài đặt bàn phím rồi chọn nó.',
    },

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
      installing: 'Đang cài, Vilex sẽ tự mở lại',
      offline: 'Chưa nối được GitHub, thử lại',
      none: 'Chưa có bản phát hành nào',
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
    allow: 'Let Vilex receive keys',
    tabTyping: 'Typing',
    tabWords: 'Changed words',
    method: 'Input method',
    guess: 'Guess missing marks',
    switchKey: 'Switch key',
    switchKeyDetail: 'Tap it to change a wrong guess',
    toneStyle: 'Tone mark position',
    toneStyleDetail: 'Only differs in oa, oe and uy',
    login: 'Open at login',
    loginDetail: 'Ready to type as soon as the computer starts',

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
    hintOn: 'Click this key or press Ctrl+Shift for English.',
    hintOff: 'Click this key or press Ctrl+Shift for Vietnamese.',
    hintPaused: 'Every key goes straight to the system input.',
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
    typingHint: {
      windows: 'Type as in any app. The red V sits in the tray, next to the clock.',
      macos: 'Type as you would in any app. The V sits in the menu bar.',
      linux: 'Add Vietnamese (Vilex) in your keyboard settings, then select it.',
    },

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
      checking: 'Checking for updates',
      latest: 'You have the latest version',
      installing: 'Installing, Vilex will reopen',
      offline: 'Could not reach GitHub, try again',
      none: 'No release available yet',
      failed: 'Could not install, try again',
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
