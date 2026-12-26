//! Edit this file first. IDs identify sessions even when titles repeat.
//! Day is a zero-based index into DAYS. Use at(hour, minute) for local times.
use crate::model::{Session, at};
use gpui_liquid_glass::{gpui::assets::IconName as Icon, surfaces::Scene};

pub const TITLE: &str = "叠印";
pub const EDITION: &str = "城市设计周";
pub const MARK: Icon = Icon::Layers;
pub const DAYS: [&str; 2] = ["周六", "周日"];
pub const MINE: &str = "我的日程";
pub const ADD: &str = "加入日程";
pub const REMOVE: &str = "移出日程";
pub const SEARCH: &str = "搜索活动、讲者或场地";
pub const CREDIT: &str = "主讲";
pub const EMPTY: &str = "日程还是空的";

pub const SESSIONS: &[Session] = &[
    Session {
        id: "type",
        day: 0,
        start: at(9, 0),
        end: at(10, 30),
        room: "纸坊",
        title: "藏在街角的字",
        by: "郁文",
        description: "从旧招牌里挑出一个字，沿着刻痕描出它的骨架。把大家画的字排成一条街，看看哪几笔让人一眼认出那家老店。",
        art: Scene::Sunset,
    },
    Session {
        id: "light",
        day: 0,
        start: at(9, 45),
        end: at(11, 0),
        room: "放映室",
        title: "光的剖面",
        by: "叶来",
        description: "在半透明纸上叠加剪影，移动一只灯，观察窗框、树影和人群如何重新组合。最后把最喜欢的一帧装进明信片。",
        art: Scene::Alpine,
    },
    Session {
        id: "ink",
        day: 0,
        start: at(10, 30),
        end: at(11, 30),
        room: "二号厅",
        title: "一张纸的两面",
        by: "秦麦",
        description: "从一张双色海报出发，用折叠改变画面的先后顺序。每个人都能带走一本不用装订的口袋书。",
        art: Scene::Tide,
    },
    Session {
        id: "cafe",
        day: 0,
        start: at(13, 0),
        end: at(14, 0),
        room: "庭院",
        title: "从清晨第一张桌子到打烊的最后一把椅子",
        by: "林南",
        description: "跟随一间小店的开门和闭店，记录桌椅位置的变化。再用一张平面图解释人们为什么愿意在某个角落多坐十分钟。",
        art: Scene::Tide,
    },
    Session {
        id: "bind",
        day: 0,
        start: at(15, 0),
        end: at(16, 30),
        room: "纸坊",
        title: "当书脊成为画布",
        by: "江扬",
        description: "把分散的线索印在不同的书背上。几本小册排到一起，就能拼出一幅街区地图。",
        art: Scene::Sunset,
    },
    Session {
        id: "blue",
        day: 0,
        start: at(17, 0),
        end: at(18, 0),
        room: "天台",
        title: "蓝调时刻",
        by: "景然",
        description: "在日落前记录玻璃幕墙的颜色，等第一盏路灯点亮后再画一次。交换色卡，看看彼此记住了什么。",
        art: Scene::Alpine,
    },
    Session {
        id: "repeat",
        day: 1,
        start: at(9, 0),
        end: at(10, 30),
        room: "二号厅",
        title: "藏在街角的字",
        by: "郁文",
        description: "周日加开场。带上一张路过时拍下的招牌照片，和大家一起重绘一枚熟悉的字。",
        art: Scene::Sunset,
    },
    Session {
        id: "river",
        day: 1,
        start: at(10, 0),
        end: at(11, 30),
        room: "庭院",
        title: "把河岸装进口袋",
        by: "林南",
        description: "从不同角度观察同一座桥。用三张半透明的纸画下河面、桥身和桥后的人家。",
        art: Scene::Tide,
    },
    Session {
        id: "radio",
        day: 1,
        start: at(13, 30),
        end: at(14, 45),
        room: "放映室",
        title: "听见一条街",
        by: "应之",
        description: "把一段清晨的环境声画成谱。试着让另一组人只看图，就能猜到录音发生在哪里。",
        art: Scene::Alpine,
    },
    Session {
        id: "poster",
        day: 1,
        start: at(16, 0),
        end: at(17, 30),
        room: "纸坊",
        title: "只用两种颜色",
        by: "江扬",
        description: "剪一组简单图形，给熟悉的公共空间做一张活动海报。将两种油墨叠在一起，试着找到第三种颜色。",
        art: Scene::Sunset,
    },
];
