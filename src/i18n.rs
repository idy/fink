//! Every string the app shows, in Simplified Chinese and English. `{n}`
//! placeholders are filled with [`fill`].

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lang {
    Zh,
    En,
}

impl Lang {
    /// English when `GIZLET_LANG` starts with `en`, Chinese otherwise.
    pub fn from_env() -> Lang {
        match std::env::var("GIZLET_LANG") {
            Ok(v) if v.starts_with("en") => Lang::En,
            _ => Lang::Zh,
        }
    }
}

macro_rules! strings {
    ($($name:ident => ($zh:expr, $en:expr),)*) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum T { $($name,)* }

        pub const ALL: &[T] = &[$(T::$name,)*];

        pub fn tr(lang: Lang, t: T) -> &'static str {
            match t {
                $(T::$name => match lang { Lang::Zh => $zh, Lang::En => $en },)*
            }
        }
    };
}

strings! {
    AppName => ("一笔成式", "fInk"),
    Tagline => ("一笔画出轮廓，一串圆把它写成公式", "Draw one outline. A chain of circles turns it into a formula."),
    Presets => ("预设剪影", "Silhouettes"),
    Mine => ("我的手绘", "My Drawings"),
    NewDrawing => ("新手绘", "New drawing"),
    Tabs => ("切换", "Switch"),
    Open => ("打开", "Open"),
    Choose => ("选择", "Choose"),
    Delete => ("删除", "Delete"),
    Quit => ("退出", "Quit"),
    Back => ("返回", "Back"),
    TermsShort => ("{n} 项", "{n} terms"),
    EmptyMine => ("还没有手绘作品。选「新手绘」，一笔画出你的轮廓。", "No drawings yet. Choose New drawing and outline anything in one stroke."),

    PenDown => ("落笔", "Pen down"),
    PenUp => ("收笔", "Finish"),
    Stick => ("左摇杆描线", "Stick draws"),
    Nudge => ("十字键微调", "D-pad nudges"),
    Discard => ("放弃", "Discard"),
    DrawIntro => ("移到起点，按确认键落笔。画完再按一次，轮廓自动闭合。", "Move to a starting point and press confirm. Press it again to finish; the outline closes itself."),
    Drawing => ("描线中……再按一次确认键收笔并闭合。", "Drawing… press confirm again to finish and close the outline."),
    TooShort => ("这一笔太短了，再多画一些", "That stroke is too short. Keep drawing."),

    NameTitle => ("给作品起个名字", "Name your drawing"),
    Shift => ("大小写", "Shift"),
    Space => ("空格", "Space"),
    Done => ("完成", "Done"),
    Type => ("输入", "Type"),
    Erase => ("删字", "Erase"),
    DefaultName => ("手绘 {n}", "Sketch {n}"),
    Saved => ("已保存", "Saved"),

    Terms => ("项数", "Terms"),
    Speed => ("速度", "Speed"),
    Pause => ("暂停", "Pause"),
    Play => ("播放", "Play"),
    Outline => ("原稿", "Outline"),
    Share => ("分享", "Share"),
    Formula => ("公式", "Formula"),
    Scroll => ("滚动", "Scroll"),
    Chain => ("每个圆按自己的频率转动，链尾的笔尖画出 z(t)", "Each circle turns at its own speed; the last tip draws z(t)"),

    ShareTitle => ("扫码回放", "Scan to replay"),
    ShareBody => ("用手机扫码，打开网页回放这条曲线，并复制它的公式 z(t)。", "Scan with a phone to replay this curve on the web and copy its formula z(t)."),
    Close => ("关闭", "Close"),

    DeleteAsk => ("删除「{n}」？", "Delete “{n}”?"),
    DeleteNote => ("笔迹、系数和项数都会一起删除。", "Its stroke, coefficients and term count go with it."),
    Cancel => ("取消", "Cancel"),

    Heart => ("心", "Heart"),
    Star => ("星", "Star"),
    Cat => ("猫", "Cat"),
    Fish => ("鱼", "Fish"),
    Swallow => ("燕", "Swallow"),
    Rabbit => ("兔", "Rabbit"),
    Note => ("音符", "Note"),
    Pi => ("圆周率", "Pi"),
}

/// `tr` with `{n}` replaced by `n`.
pub fn fill(lang: Lang, t: T, n: impl std::fmt::Display) -> String {
    tr(lang, t).replace("{n}", &n.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_string_has_both_languages() {
        for &t in ALL {
            assert!(!tr(Lang::Zh, t).is_empty() && !tr(Lang::En, t).is_empty(), "{t:?}");
        }
        assert_eq!(fill(Lang::En, T::TermsShort, 12), "12 terms");
    }
}
