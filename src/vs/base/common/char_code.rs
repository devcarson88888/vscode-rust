// Copyright (c) Microsoft Corporation. All rights reserved.
// Licensed under the MIT License. See License.txt in the project root for license information.
//
// Ported from src/vs/base/common/charCode.ts (VS Code 1.150).
// An inlined enum containing useful character codes.

pub const NULL: u16 = 0;
//**
// The `\b` character.
///
pub const BACKSPACE: u16 = 8;
//**
// The `\t` character.
///
pub const TAB: u16 = 9;
//**
// The `\n` character.
///
pub const LINE_FEED: u16 = 10;
//**
// The `\r` character.
///
pub const CARRIAGE_RETURN: u16 = 13;
pub const SPACE: u16 = 32;
//**
// The `!` character.
///
pub const EXCLAMATION_MARK: u16 = 33;
//**
// The `"` character.
///
pub const DOUBLE_QUOTE: u16 = 34;
//**
// The `#` character.
///
pub const HASH: u16 = 35;
//**
// The `$` character.
///
pub const DOLLAR_SIGN: u16 = 36;
//**
// The `%` character.
///
pub const PERCENT_SIGN: u16 = 37;
//**
// The `&` character.
///
pub const AMPERSAND: u16 = 38;
//**
// The `'` character.
///
pub const SINGLE_QUOTE: u16 = 39;
//**
// The `(` character.
///
pub const OPEN_PAREN: u16 = 40;
//**
// The `)` character.
///
pub const CLOSE_PAREN: u16 = 41;
//**
// The `*` character.
///
pub const ASTERISK: u16 = 42;
//**
// The `+` character.
///
pub const PLUS: u16 = 43;
//**
// The `,` character.
///
pub const COMMA: u16 = 44;
//**
// The `-` character.
///
pub const DASH: u16 = 45;
//**
// The `.` character.
///
pub const PERIOD: u16 = 46;
//**
// The `/` character.
///
pub const SLASH: u16 = 47;
pub const DIGIT0: u16 = 48;
pub const DIGIT1: u16 = 49;
pub const DIGIT2: u16 = 50;
pub const DIGIT3: u16 = 51;
pub const DIGIT4: u16 = 52;
pub const DIGIT5: u16 = 53;
pub const DIGIT6: u16 = 54;
pub const DIGIT7: u16 = 55;
pub const DIGIT8: u16 = 56;
pub const DIGIT9: u16 = 57;
//**
// The `:` character.
///
pub const COLON: u16 = 58;
//**
// The `;` character.
///
pub const SEMICOLON: u16 = 59;
//**
// The `<` character.
///
pub const LESS_THAN: u16 = 60;
//**
// The `=` character.
///
pub const EQUALS: u16 = 61;
//**
// The `>` character.
///
pub const GREATER_THAN: u16 = 62;
//**
// The `?` character.
///
pub const QUESTION_MARK: u16 = 63;
//**
// The `@` character.
///
pub const AT_SIGN: u16 = 64;
pub const A: u16 = 65;
pub const B: u16 = 66;
pub const C: u16 = 67;
pub const D: u16 = 68;
pub const E: u16 = 69;
pub const F: u16 = 70;
pub const G: u16 = 71;
pub const H: u16 = 72;
pub const I: u16 = 73;
pub const J: u16 = 74;
pub const K: u16 = 75;
pub const L: u16 = 76;
pub const M: u16 = 77;
pub const N: u16 = 78;
pub const O: u16 = 79;
pub const P: u16 = 80;
pub const Q: u16 = 81;
pub const R: u16 = 82;
pub const S: u16 = 83;
pub const T: u16 = 84;
pub const U: u16 = 85;
pub const V: u16 = 86;
pub const W: u16 = 87;
pub const X: u16 = 88;
pub const Y: u16 = 89;
pub const Z: u16 = 90;
//**
// The `[` character.
///
pub const OPEN_SQUARE_BRACKET: u16 = 91;
//**
// The `\` character.
///
pub const BACKSLASH: u16 = 92;
//**
// The `]` character.
///
pub const CLOSE_SQUARE_BRACKET: u16 = 93;
//**
// The `^` character.
///
pub const CARET: u16 = 94;
//**
// The `_` character.
///
pub const UNDERLINE: u16 = 95;
//**
// The ``(`)`` character.
///
pub const BACK_TICK: u16 = 96;
pub const A_LOWER: u16 = 97;
pub const B_LOWER: u16 = 98;
pub const C_LOWER: u16 = 99;
pub const D_LOWER: u16 = 100;
pub const E_LOWER: u16 = 101;
pub const F_LOWER: u16 = 102;
pub const G_LOWER: u16 = 103;
pub const H_LOWER: u16 = 104;
pub const I_LOWER: u16 = 105;
pub const J_LOWER: u16 = 106;
pub const K_LOWER: u16 = 107;
pub const L_LOWER: u16 = 108;
pub const M_LOWER: u16 = 109;
pub const N_LOWER: u16 = 110;
pub const O_LOWER: u16 = 111;
pub const P_LOWER: u16 = 112;
pub const Q_LOWER: u16 = 113;
pub const R_LOWER: u16 = 114;
pub const S_LOWER: u16 = 115;
pub const T_LOWER: u16 = 116;
pub const U_LOWER: u16 = 117;
pub const V_LOWER: u16 = 118;
pub const W_LOWER: u16 = 119;
pub const X_LOWER: u16 = 120;
pub const Y_LOWER: u16 = 121;
pub const Z_LOWER: u16 = 122;
//**
// The `{` character.
///
pub const OPEN_CURLY_BRACE: u16 = 123;
//**
// The `|` character.
///
pub const PIPE: u16 = 124;
//**
// The `}` character.
///
pub const CLOSE_CURLY_BRACE: u16 = 125;
//**
// The `~` character.
///
pub const TILDE: u16 = 126;
//**
// The &nbsp; (no-break space) character.
// Unicode Character 'NO-BREAK SPACE' (U+00A0)
///
pub const NO_BREAK_SPACE: u16 = 160;
pub const U_COMBINING_GRAVE_ACCENT: u16 = 0x0300;
pub const U_COMBINING_ACUTE_ACCENT: u16 = 0x0301;
pub const U_COMBINING_CIRCUMFLEX_ACCENT: u16 = 0x0302;
pub const U_COMBINING_TILDE: u16 = 0x0303;
pub const U_COMBINING_MACRON: u16 = 0x0304;
pub const U_COMBINING_OVERLINE: u16 = 0x0305;
pub const U_COMBINING_BREVE: u16 = 0x0306;
pub const U_COMBINING_DOT_ABOVE: u16 = 0x0307;
pub const U_COMBINING_DIAERESIS: u16 = 0x0308;
pub const U_COMBINING_HOOK_ABOVE: u16 = 0x0309;
pub const U_COMBINING_RING_ABOVE: u16 = 0x030A;
pub const U_COMBINING_DOUBLE_ACUTE_ACCENT: u16 = 0x030B;
pub const U_COMBINING_CARON: u16 = 0x030C;
pub const U_COMBINING_VERTICAL_LINE_ABOVE: u16 = 0x030D;
pub const U_COMBINING_DOUBLE_VERTICAL_LINE_ABOVE: u16 = 0x030E;
pub const U_COMBINING_DOUBLE_GRAVE_ACCENT: u16 = 0x030F;
pub const U_COMBINING_CANDRABINDU: u16 = 0x0310;
pub const U_COMBINING_INVERTED_BREVE: u16 = 0x0311;
pub const U_COMBINING_TURNED_COMMA_ABOVE: u16 = 0x0312;
pub const U_COMBINING_COMMA_ABOVE: u16 = 0x0313;
pub const U_COMBINING_REVERSED_COMMA_ABOVE: u16 = 0x0314;
pub const U_COMBINING_COMMA_ABOVE_RIGHT: u16 = 0x0315;
pub const U_COMBINING_GRAVE_ACCENT_BELOW: u16 = 0x0316;
pub const U_COMBINING_ACUTE_ACCENT_BELOW: u16 = 0x0317;
pub const U_COMBINING_LEFT_TACK_BELOW: u16 = 0x0318;
pub const U_COMBINING_RIGHT_TACK_BELOW: u16 = 0x0319;
pub const U_COMBINING_LEFT_ANGLE_ABOVE: u16 = 0x031A;
pub const U_COMBINING_HORN: u16 = 0x031B;
pub const U_COMBINING_LEFT_HALF_RING_BELOW: u16 = 0x031C;
pub const U_COMBINING_UP_TACK_BELOW: u16 = 0x031D;
pub const U_COMBINING_DOWN_TACK_BELOW: u16 = 0x031E;
pub const U_COMBINING_PLUS_SIGN_BELOW: u16 = 0x031F;
pub const U_COMBINING_MINUS_SIGN_BELOW: u16 = 0x0320;
pub const U_COMBINING_PALATALIZED_HOOK_BELOW: u16 = 0x0321;
pub const U_COMBINING_RETROFLEX_HOOK_BELOW: u16 = 0x0322;
pub const U_COMBINING_DOT_BELOW: u16 = 0x0323;
pub const U_COMBINING_DIAERESIS_BELOW: u16 = 0x0324;
pub const U_COMBINING_RING_BELOW: u16 = 0x0325;
pub const U_COMBINING_COMMA_BELOW: u16 = 0x0326;
pub const U_COMBINING_CEDILLA: u16 = 0x0327;
pub const U_COMBINING_OGONEK: u16 = 0x0328;
pub const U_COMBINING_VERTICAL_LINE_BELOW: u16 = 0x0329;
pub const U_COMBINING_BRIDGE_BELOW: u16 = 0x032A;
pub const U_COMBINING_INVERTED_DOUBLE_ARCH_BELOW: u16 = 0x032B;
pub const U_COMBINING_CARON_BELOW: u16 = 0x032C;
pub const U_COMBINING_CIRCUMFLEX_ACCENT_BELOW: u16 = 0x032D;
pub const U_COMBINING_BREVE_BELOW: u16 = 0x032E;
pub const U_COMBINING_INVERTED_BREVE_BELOW: u16 = 0x032F;
pub const U_COMBINING_TILDE_BELOW: u16 = 0x0330;
pub const U_COMBINING_MACRON_BELOW: u16 = 0x0331;
pub const U_COMBINING_LOW_LINE: u16 = 0x0332;
pub const U_COMBINING_DOUBLE_LOW_LINE: u16 = 0x0333;
pub const U_COMBINING_TILDE_OVERLAY: u16 = 0x0334;
pub const U_COMBINING_SHORT_STROKE_OVERLAY: u16 = 0x0335;
pub const U_COMBINING_LONG_STROKE_OVERLAY: u16 = 0x0336;
pub const U_COMBINING_SHORT_SOLIDUS_OVERLAY: u16 = 0x0337;
pub const U_COMBINING_LONG_SOLIDUS_OVERLAY: u16 = 0x0338;
pub const U_COMBINING_RIGHT_HALF_RING_BELOW: u16 = 0x0339;
pub const U_COMBINING_INVERTED_BRIDGE_BELOW: u16 = 0x033A;
pub const U_COMBINING_SQUARE_BELOW: u16 = 0x033B;
pub const U_COMBINING_SEAGULL_BELOW: u16 = 0x033C;
pub const U_COMBINING_X_ABOVE: u16 = 0x033D;
pub const U_COMBINING_VERTICAL_TILDE: u16 = 0x033E;
pub const U_COMBINING_DOUBLE_OVERLINE: u16 = 0x033F;
pub const U_COMBINING_GRAVE_TONE_MARK: u16 = 0x0340;
pub const U_COMBINING_ACUTE_TONE_MARK: u16 = 0x0341;
pub const U_COMBINING_GREEK_PERISPOMENI: u16 = 0x0342;
pub const U_COMBINING_GREEK_KORONIS: u16 = 0x0343;
pub const U_COMBINING_GREEK_DIALYTIKA_TONOS: u16 = 0x0344;
pub const U_COMBINING_GREEK_YPOGEGRAMMENI: u16 = 0x0345;
pub const U_COMBINING_BRIDGE_ABOVE: u16 = 0x0346;
pub const U_COMBINING_EQUALS_SIGN_BELOW: u16 = 0x0347;
pub const U_COMBINING_DOUBLE_VERTICAL_LINE_BELOW: u16 = 0x0348;
pub const U_COMBINING_LEFT_ANGLE_BELOW: u16 = 0x0349;
pub const U_COMBINING_NOT_TILDE_ABOVE: u16 = 0x034A;
pub const U_COMBINING_HOMOTHETIC_ABOVE: u16 = 0x034B;
pub const U_COMBINING_ALMOST_EQUAL_TO_ABOVE: u16 = 0x034C;
pub const U_COMBINING_LEFT_RIGHT_ARROW_BELOW: u16 = 0x034D;
pub const U_COMBINING_UPWARDS_ARROW_BELOW: u16 = 0x034E;
pub const U_COMBINING_GRAPHEME_JOINER: u16 = 0x034F;
pub const U_COMBINING_RIGHT_ARROWHEAD_ABOVE: u16 = 0x0350;
pub const U_COMBINING_LEFT_HALF_RING_ABOVE: u16 = 0x0351;
pub const U_COMBINING_FERMATA: u16 = 0x0352;
pub const U_COMBINING_X_BELOW: u16 = 0x0353;
pub const U_COMBINING_LEFT_ARROWHEAD_BELOW: u16 = 0x0354;
pub const U_COMBINING_RIGHT_ARROWHEAD_BELOW: u16 = 0x0355;
pub const U_COMBINING_RIGHT_ARROWHEAD_AND_UP_ARROWHEAD_BELOW: u16 = 0x0356;
pub const U_COMBINING_RIGHT_HALF_RING_ABOVE: u16 = 0x0357;
pub const U_COMBINING_DOT_ABOVE_RIGHT: u16 = 0x0358;
pub const U_COMBINING_ASTERISK_BELOW: u16 = 0x0359;
pub const U_COMBINING_DOUBLE_RING_BELOW: u16 = 0x035A;
pub const U_COMBINING_ZIGZAG_ABOVE: u16 = 0x035B;
pub const U_COMBINING_DOUBLE_BREVE_BELOW: u16 = 0x035C;
pub const U_COMBINING_DOUBLE_BREVE: u16 = 0x035D;
pub const U_COMBINING_DOUBLE_MACRON: u16 = 0x035E;
pub const U_COMBINING_DOUBLE_MACRON_BELOW: u16 = 0x035F;
pub const U_COMBINING_DOUBLE_TILDE: u16 = 0x0360;
pub const U_COMBINING_DOUBLE_INVERTED_BREVE: u16 = 0x0361;
pub const U_COMBINING_DOUBLE_RIGHTWARDS_ARROW_BELOW: u16 = 0x0362;
pub const U_COMBINING_LATIN_SMALL_LETTER_A: u16 = 0x0363;
pub const U_COMBINING_LATIN_SMALL_LETTER_E: u16 = 0x0364;
pub const U_COMBINING_LATIN_SMALL_LETTER_I: u16 = 0x0365;
pub const U_COMBINING_LATIN_SMALL_LETTER_O: u16 = 0x0366;
pub const U_COMBINING_LATIN_SMALL_LETTER_U: u16 = 0x0367;
pub const U_COMBINING_LATIN_SMALL_LETTER_C: u16 = 0x0368;
pub const U_COMBINING_LATIN_SMALL_LETTER_D: u16 = 0x0369;
pub const U_COMBINING_LATIN_SMALL_LETTER_H: u16 = 0x036A;
pub const U_COMBINING_LATIN_SMALL_LETTER_M: u16 = 0x036B;
pub const U_COMBINING_LATIN_SMALL_LETTER_R: u16 = 0x036C;
pub const U_COMBINING_LATIN_SMALL_LETTER_T: u16 = 0x036D;
pub const U_COMBINING_LATIN_SMALL_LETTER_V: u16 = 0x036E;
pub const U_COMBINING_LATIN_SMALL_LETTER_X: u16 = 0x036F;
//**
// Unicode Character 'LINE SEPARATOR' (U+2028)
// http://www.fileformat.info/info/unicode/char/2028/index.htm
///
pub const LINE_SEPARATOR: u16 = 0x2028;
//**
// Unicode Character 'PARAGRAPH SEPARATOR' (U+2029)
// http://www.fileformat.info/info/unicode/char/2029/index.htm
///
pub const PARAGRAPH_SEPARATOR: u16 = 0x2029;
//**
// Unicode Character 'NEXT LINE' (U+0085)
// http://www.fileformat.info/info/unicode/char/0085/index.htm
///
pub const NEXT_LINE: u16 = 0x0085;
/// http://www.fileformat.info/info/unicode/category/Sk/list.htm
pub const U_CIRCUMFLEX: u16 = 0x005E;
pub const U_GRAVE_ACCENT: u16 = 0x0060;
pub const U_DIAERESIS: u16 = 0x00A8;
pub const U_MACRON: u16 = 0x00AF;
pub const U_ACUTE_ACCENT: u16 = 0x00B4;
pub const U_CEDILLA: u16 = 0x00B8;
pub const U_MODIFIER_LETTER_LEFT_ARROWHEAD: u16 = 0x02C2;
pub const U_MODIFIER_LETTER_RIGHT_ARROWHEAD: u16 = 0x02C3;
pub const U_MODIFIER_LETTER_UP_ARROWHEAD: u16 = 0x02C4;
pub const U_MODIFIER_LETTER_DOWN_ARROWHEAD: u16 = 0x02C5;
pub const U_MODIFIER_LETTER_CENTRED_RIGHT_HALF_RING: u16 = 0x02D2;
pub const U_MODIFIER_LETTER_CENTRED_LEFT_HALF_RING: u16 = 0x02D3;
pub const U_MODIFIER_LETTER_UP_TACK: u16 = 0x02D4;
pub const U_MODIFIER_LETTER_DOWN_TACK: u16 = 0x02D5;
pub const U_MODIFIER_LETTER_PLUS_SIGN: u16 = 0x02D6;
pub const U_MODIFIER_LETTER_MINUS_SIGN: u16 = 0x02D7;
pub const U_BREVE: u16 = 0x02D8;
pub const U_DOT_ABOVE: u16 = 0x02D9;
pub const U_RING_ABOVE: u16 = 0x02DA;
pub const U_OGONEK: u16 = 0x02DB;
pub const U_SMALL_TILDE: u16 = 0x02DC;
pub const U_DOUBLE_ACUTE_ACCENT: u16 = 0x02DD;
pub const U_MODIFIER_LETTER_RHOTIC_HOOK: u16 = 0x02DE;
pub const U_MODIFIER_LETTER_CROSS_ACCENT: u16 = 0x02DF;
pub const U_MODIFIER_LETTER_EXTRA_HIGH_TONE_BAR: u16 = 0x02E5;
pub const U_MODIFIER_LETTER_HIGH_TONE_BAR: u16 = 0x02E6;
pub const U_MODIFIER_LETTER_MID_TONE_BAR: u16 = 0x02E7;
pub const U_MODIFIER_LETTER_LOW_TONE_BAR: u16 = 0x02E8;
pub const U_MODIFIER_LETTER_EXTRA_LOW_TONE_BAR: u16 = 0x02E9;
pub const U_MODIFIER_LETTER_YIN_DEPARTING_TONE_MARK: u16 = 0x02EA;
pub const U_MODIFIER_LETTER_YANG_DEPARTING_TONE_MARK: u16 = 0x02EB;
pub const U_MODIFIER_LETTER_UNASPIRATED: u16 = 0x02ED;
pub const U_MODIFIER_LETTER_LOW_DOWN_ARROWHEAD: u16 = 0x02EF;
pub const U_MODIFIER_LETTER_LOW_UP_ARROWHEAD: u16 = 0x02F0;
pub const U_MODIFIER_LETTER_LOW_LEFT_ARROWHEAD: u16 = 0x02F1;
pub const U_MODIFIER_LETTER_LOW_RIGHT_ARROWHEAD: u16 = 0x02F2;
pub const U_MODIFIER_LETTER_LOW_RING: u16 = 0x02F3;
pub const U_MODIFIER_LETTER_MIDDLE_GRAVE_ACCENT: u16 = 0x02F4;
pub const U_MODIFIER_LETTER_MIDDLE_DOUBLE_GRAVE_ACCENT: u16 = 0x02F5;
pub const U_MODIFIER_LETTER_MIDDLE_DOUBLE_ACUTE_ACCENT: u16 = 0x02F6;
pub const U_MODIFIER_LETTER_LOW_TILDE: u16 = 0x02F7;
pub const U_MODIFIER_LETTER_RAISED_COLON: u16 = 0x02F8;
pub const U_MODIFIER_LETTER_BEGIN_HIGH_TONE: u16 = 0x02F9;
pub const U_MODIFIER_LETTER_END_HIGH_TONE: u16 = 0x02FA;
pub const U_MODIFIER_LETTER_BEGIN_LOW_TONE: u16 = 0x02FB;
pub const U_MODIFIER_LETTER_END_LOW_TONE: u16 = 0x02FC;
pub const U_MODIFIER_LETTER_SHELF: u16 = 0x02FD;
pub const U_MODIFIER_LETTER_OPEN_SHELF: u16 = 0x02FE;
pub const U_MODIFIER_LETTER_LOW_LEFT_ARROW: u16 = 0x02FF;
pub const U_GREEK_LOWER_NUMERAL_SIGN: u16 = 0x0375;
pub const U_GREEK_TONOS: u16 = 0x0384;
pub const U_GREEK_DIALYTIKA_TONOS: u16 = 0x0385;
pub const U_GREEK_KORONIS: u16 = 0x1FBD;
pub const U_GREEK_PSILI: u16 = 0x1FBF;
pub const U_GREEK_PERISPOMENI: u16 = 0x1FC0;
pub const U_GREEK_DIALYTIKA_AND_PERISPOMENI: u16 = 0x1FC1;
pub const U_GREEK_PSILI_AND_VARIA: u16 = 0x1FCD;
pub const U_GREEK_PSILI_AND_OXIA: u16 = 0x1FCE;
pub const U_GREEK_PSILI_AND_PERISPOMENI: u16 = 0x1FCF;
pub const U_GREEK_DASIA_AND_VARIA: u16 = 0x1FDD;
pub const U_GREEK_DASIA_AND_OXIA: u16 = 0x1FDE;
pub const U_GREEK_DASIA_AND_PERISPOMENI: u16 = 0x1FDF;
pub const U_GREEK_DIALYTIKA_AND_VARIA: u16 = 0x1FED;
pub const U_GREEK_DIALYTIKA_AND_OXIA: u16 = 0x1FEE;
pub const U_GREEK_VARIA: u16 = 0x1FEF;
pub const U_GREEK_OXIA: u16 = 0x1FFD;
pub const U_GREEK_DASIA: u16 = 0x1FFE;
pub const U_IDEOGRAPHIC_FULL_STOP: u16 = 0x3002;
pub const U_LEFT_CORNER_BRACKET: u16 = 0x300C;
pub const U_RIGHT_CORNER_BRACKET: u16 = 0x300D;
pub const U_LEFT_BLACK_LENTICULAR_BRACKET: u16 = 0x3010;
pub const U_RIGHT_BLACK_LENTICULAR_BRACKET: u16 = 0x3011;
pub const U_OVERLINE: u16 = 0x203E;
//**
// UTF-8 BOM
// Unicode Character 'ZERO WIDTH NO-BREAK SPACE' (U+FEFF)
// http://www.fileformat.info/info/unicode/char/feff/index.htm
///
pub const UTF8_BOM: u16 = 65279;
pub const U_FULLWIDTH_SEMICOLON: u16 = 0xFF1B;
pub const U_FULLWIDTH_COMMA: u16 = 0xFF0C;
