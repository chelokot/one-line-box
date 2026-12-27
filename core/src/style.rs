/// How far away the eye is, fitted to a drawing of Foust.
pub const CAMERA: f64 = 705.0;

/// From one stroke of a row to the next.
pub const PITCH: f64 = 8.85;
/// How long the strokes are where a way turns from one edge to another.
pub const TURNED: f64 = 16.0;
/// Where a stroke bends, as a part of its length.
pub const KNEE: f64 = 0.58;
/// How much each half of a stroke leans with the edges that it follows, in front, on the silhouette and behind.
pub const LEAN: [[f64; 2]; 3] = [[1.45, 1.35], [1.45, 1.35], [1.35, 1.35]];
pub const SOFT: f64 = 0.29;
/// Which of two rows wins the corner where they meet, by the axis of its edge. The silhouette counts as one.
pub const RANK: [f64; 3] = [4.0, 5.5, 2.5];
/// How much of the line is one round corner.
pub const ROUND: f64 = 3.2;

/// Half of the width of a channel.
pub const WIDE: f64 = 10.0;
/// From the outer side of the figure or of one of its bars to the middle of the line there.
pub const HAIR: f64 = 0.96;
/// From the end of one channel to the end of the next.
pub const PLUG: f64 = 5.36;
/// How far from the corner nearest to the eye the channels end while all of them are closed.
pub const HUB: f64 = 11.49;
/// The farthest that they end from any corner.
pub const FARTHEST: f64 = 40.99;
/// From a stroke to what it must not touch.
pub const SLIP: f64 = 2.17;
/// How much closer than that its foot may stand to what it leans away from.
pub const FOOT: f64 = 4.37;
/// From a stroke to the end of its side before it starts to grow.
pub const WHITE: f64 = 0.5;
/// How many strokes make room so that a row goes on up to its end, over how much of the way they go back when there is place for one more,
/// after how much of it that one begins to grow, and how much longer it gets when its side goes on one unit farther.
pub const FOLLOW: usize = 4;
pub const BACK: f64 = 1.0;
pub const LATE: f64 = 0.75;
pub const QUICK: f64 = 50.0;
/// How much more room than it needs the last stroke of a row has, so that it can be long.
pub const EASY: f64 = 3.0;
/// From where on a channel is wide enough for a stroke in it, until that is as long as it can be.
pub const WHITE_ASIDE: f64 = 3.34;
/// How much wider than the channel its opening is, on each side.
pub const LIP: f64 = 5.6;
/// From the strokes in front to the end of a channel behind them.
pub const OVER: f64 = 3.2;
/// From the wall of a channel in front to a channel behind that runs beside it.
pub const BESIDE: f64 = 10.63;
/// How far behind a row in front the far corner of the box is at least when the channel from there still gets to that row.
pub const REACHES: f64 = 31.0;
/// From a stroke that hangs to the other side of its row.
pub const TIP: f64 = 6.04;
/// How far before its end a channel behind turns aside to follow the row in front.
pub const SLIT: f64 = 4.6;
/// How far a closing may lean.
pub const SLANT: f64 = 60.0;

/// How much longer a stroke gets when it has one more unit of room.
pub const STEEP: f64 = 8.0;
/// How much longer a channel gets when its face looks one unit thicker.
pub const GROW: f64 = 80.32;
/// How thick a face has to look for channels on it, for a channel to its third side, and for channels behind it.
pub const THIN: f64 = 9.8;
pub const SLID: f64 = 0.76;
/// How much thicker it looks from the moment when a channel begins to close at an end until it is closed,
/// and how long it stays closed there, until another channel comes from the outside.
pub const SHUT: f64 = 6.08;
pub const STAY: f64 = 3.0;
/// Over how much of its thickness a face that gets thin turns the way out of a channel to go straight through it.
pub const SWING: f64 = 5.0;
pub const SUNK: f64 = 13.58;
pub const OPEN: f64 = 40.0;
pub const DEEP: f64 = 4.0;
/// Over how much of their thickness faces that turn to the eye begin to count, and how short strokes get before their row goes away.
pub const SHY: f64 = 3.0;
pub const FLAT: f64 = 1.0;
/// From the strokes of an edge in front to the channel along an edge that runs beside it farther away.
pub const PASSES: f64 = 4.0;
/// From the strokes that go on past the end of a channel behind to this end.
pub const PASSED: f64 = 4.0;
/// Over how much of their thickness the faces at both ends of such a channel change which one of them it is closed at.
pub const SHIFT: f64 = 6.0;
/// How much of its strokes an edge in front keeps there at least.
pub const CROWD: f64 = 0.7;
/// How long before a channel opens the strokes begin to make room for it.
pub const ROOM: f64 = 34.26;
pub const EASE: f64 = 9.67;
/// How fast two branches grow while they turn away from each other.
pub const APART: f64 = 14.0;

pub const PAST: f64 = 60.0;
pub const AWAY: f64 = 81.54;
pub const FAR: f64 = 400.0;
/// How far beyond the corners of the box a stroke may be that leans back to it.
pub const BEYOND: f64 = 60.0;

/// How thick the bars of the figure are and how far from the edge they begin next to an open gap, fitted to a drawing of Foust.
pub const BAR: f64 = 14.7;
pub const GAP: f64 = 19.2;
/// How thick a face looks when the gaps next to it are fully open.
pub const AJAR: f64 = 40.0;
/// How large a channel looks at least, however far away it is, and half of its least width.
pub const LEAST: f64 = 0.85;
pub const NARROW: f64 = 2.6;
/// How long the strokes on the silhouette may get, and over what they go on.
pub const LONG: f64 = 116.92;
pub const SPAN: f64 = 6.0;
/// How much farther a bar counts that runs across a row.
pub const ASKEW: f64 = 60.0;

/// Two strands closer than this do not both stay, and at this distance they do not mind each other.
pub const CLOSE: f64 = 1.8;
pub const CLEAR: f64 = 2.3;
/// So much of a stroke is free to be close to what is next to it on the way.
pub const FREE: f64 = 3.0;
/// With less of the way than this between them, two strands are next to each other.
pub const NEXT: f64 = 8.0;
/// How many strokes share the way across a channel at most, and how far from its walls that way may go aside.
pub const SHARED: usize = 14;
pub const TURN: [f64; 2] = [1.43, 6.24];

/// How much place a stroke that grows into an empty place leaves to what is next to it, how far beyond the figure it may be, and how long it is at least.
pub const GAPS: f64 = 1.9;
pub const EDGE: f64 = 1.5;
pub const SEEN: f64 = 4.0;
/// How much of its width is left at least where the place is narrow.
pub const THINNEST: f64 = 0.6;
/// How far from the end of its side it stands at least, in steps of its row.
pub const INSET: f64 = 0.4;
/// How much longer than its row it may get, and from where on it is far away from something.
pub const MORE: f64 = 1.4;
pub const NEAR: f64 = 12.0;

/// How far the middle of a stroke bows out, and how much its two halves have to lean against each other to turn that around.
pub const BOW: f64 = 3.2;
pub const AGAINST: f64 = 0.4;
/// How much of that is left inside of a crossing.
pub const CALM: f64 = 0.15;
/// How different the strokes of a row are: how much of its length a stroke may lack, and how far it leans and bows aside.
pub const SHORT: f64 = 0.09;
pub const ASIDE: f64 = 0.42;
/// How wide a stroke is from its foot over its knee to its tip, and how much the last ones differ.
pub const BODY: [f64; 6] = [1.0, 0.9, 0.95, 1.1, 0.92, 0.92];
pub const FULL: f64 = 0.08;
/// How thick the line is, on a straight way without anything else.
pub const PEN: f64 = 1.56;
pub const LIGHT: f64 = 0.96;
/// How much more or less that is along a stroke, how much more where the line bends, and how much less where it runs down to the right.
pub const HEAVY: f64 = 0.25;
pub const BLOT: f64 = 0.3;
pub const FALL: [f64; 2] = [0.036, 0.035];
