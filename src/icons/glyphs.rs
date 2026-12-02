//! Glyph geometry. Each arm defines one icon in a 24 × 24 coordinate space.
use super::{Icon, Ink, Mark, fill, stroke};

macro_rules! glyph {
    ($($kind:ident $path:literal),+ $(,)?) => { const { &[$(glyph!(@mark $kind $path)),+] } };
    (@mark line $path:literal) => { stroke($path, Ink::Foreground) };
    (@mark blue $path:literal) => { stroke($path, Ink::Accent) };
    (@mark red $path:literal) => { stroke($path, Ink::Alert) };
    (@mark solid $path:literal) => { fill($path, Ink::Foreground) };
    (@mark dot $path:literal) => { fill($path, Ink::Accent) };
}

pub(super) fn artwork(icon: Icon) -> &'static [Mark] {
    use Icon::*;
    match icon {
        // Selection and painting tools.
        RectangleSelect => {
            glyph![line "M4 8V4H8 M11 4H13 M16 4H20V8 M20 11V13 M20 16V20H16 M13 20H11 M8 20H4V16 M4 13V11"]
        }
        MovePixels => glyph![line "M7 17L4 3L18 10L12 12L10 18Z", blue "M15 17H21M18 14V20"],
        Lasso => {
            glyph![line "M7 17C3 16 2 13 4 9C6 4 15 3 19 7C23 11 20 16 14 17C9 18 6 15 8 13C10 11 14 13 13 17C12 20 9 21 6 21"]
        }
        MoveSelection => {
            glyph![line "M12 3V21M3 12H21 M9 6L12 3L15 6 M9 18L12 21L15 18 M6 9L3 12L6 15 M18 9L21 12L18 15"]
        }
        EllipseSelect => {
            glyph![line "M4 9Q5 6 8 5 M11 4H13 M16 5Q19 6 20 9 M21 11V13 M20 15Q19 18 16 19 M13 20H11 M8 19Q5 18 4 15 M3 13V11"]
        }
        Zoom => {
            glyph![line "M16 16L21 21 M18 10.5A7.5 7.5 0 1 1 3 10.5A7.5 7.5 0 1 1 18 10.5Z", blue "M7.5 10.5H13.5 M10.5 7.5V13.5"]
        }
        MagicWand => {
            glyph![line "M4 17L14 7Q15 6 16 7L18 9Q19 10 18 11L8 21Q7 22 6 21L4 19Q3 18 4 17Z M12 9L16 13", blue "M5 4V8 M3 6H7 M19 2V6 M17 4H21 M20 15V19 M18 17H22"]
        }
        Pan => {
            glyph![line "M8 12V6Q8 4 10 4Q12 4 12 6V11 M12 10V4Q12 2 14 2Q16 2 16 4V11 M16 9Q16 7 18 7Q20 7 20 9V15Q20 22 14 22H13Q9 22 7 18L4 14Q3 12 5 11Q6 10 8 12L10 15"]
        }
        Bucket => {
            glyph![line "M4 12L11 5L19 13L12 20Q11 21 10 20L4 14Q3 13 4 12Z M5 12H18 M8 3L13 8", dot "M20 14C20 17 23 18 22 20C21 23 17 22 17 20C17 18 19 17 20 14Z"]
        }
        Gradient => {
            glyph![line "M4 5H20Q21 5 21 6V18Q21 19 20 19H4Q3 19 3 18V6Q3 5 4 5Z", blue "M7 9V15 M10.5 8V16 M14 7.5V16.5", dot "M16.5 6H20V18H16.5Z"]
        }
        Brush => {
            glyph![line "M10 14L17 5Q19 2 21 4Q23 6 20 8L13 15 M10 14C7 13 5 15 5 17Q5 19 3 20C8 22 13 20 13 16Z", blue "M8.5 18L10 16.5"]
        }
        Eraser => {
            glyph![line "M3 14L12 5Q13 4 14 5L20 11Q21 12 20 13L13 20H8L3 16Q2 15 3 14Z M7 10L16 19", blue "M13 20H22"]
        }
        Pencil => {
            glyph![line "M4 20L5.5 14L16 3.5Q17 2.5 18 3.5L20.5 6Q21.5 7 20.5 8L10 18.5Z M5.5 14L10 18.5", blue "M14 5.5L18.5 10"]
        }
        Picker => {
            glyph![line "M9 8L16 2.8Q18 2 20 4Q22 6 20.8 8L16 15Z M10.5 9.5L4 16V20H8L14.5 13.5", dot "M4 19H7L4 22Z"]
        }
        CloneStamp => {
            glyph![line "M3 20H21V17Q21 15 19 15H15L16 9Q17 4 12 4Q7 4 8 9L9 15H5Q3 15 3 17Z", blue "M4 17.5H20"]
        }
        Recolor => {
            glyph![line "M5 18L10 13L13 16L8 21H5Z M10 13L17 5L20 8L13 16", blue "M4 5H12M9 2L12 5L9 8 M20 19H13M16 16L13 19L16 22"]
        }
        Text => glyph![line "M4 7V4H20V7 M12 4V20 M8 20H16"],
        Line => glyph![line "M5 18C10 17 11 7 19 6", blue "M3 17H6V20H3Z M18 4H21V7H18Z"],
        Shapes => glyph![line "M4 4H14V14H4Z", blue "M12 20L17 11L22 20Z"],
        DragDrop => {
            glyph![line "M3 6V3H6 M9 3H10 M14 3H15 M18 3H21V6 M21 9V10 M3 9V10 M3 14V15 M3 18V21H6 M9 21H10", blue "M12 12L21 15L17 17L15 21Z"]
        }

        // Drawing options and color controls.
        ToolBlend => {
            glyph![line "M8 5A5 5 0 1 0 8 15A5 5 0 1 0 8 5Z", blue "M16 9A5 5 0 1 0 16 19A5 5 0 1 0 16 9Z"]
        }
        HatchFill => {
            glyph![line "M5 4H19Q20 4 20 5V19Q20 20 19 20H5Q4 20 4 19V5Q4 4 5 4Z", blue "M5 11L11 5 M5 17L17 5 M8 20L20 8 M14 20L20 14"]
        }
        SwapColors => {
            glyph![line "M4 4H10V10H4Z M14 14H20V20H14Z", blue "M13 6H17Q19 6 19 8V11 M16.5 8.5L19 11L21.5 8.5 M11 18H7Q5 18 5 16V13 M2.5 15.5L5 13L7.5 15.5"]
        }
        ResetColors => glyph![line "M4 4H15V7 M4 4V15H7 M9 9H20V20H9Z", solid "M5 5H13V7H8V13H5Z"],
        Palette => {
            glyph![line "M12 3C17 3 21 6 21 10C21 13 19 14 16 14H14C12 14 12 15 13 17C15 20 12 22 9 21C5 20 3 17 3 12C3 7 7 3 12 3Z", blue "M7.5 11H7.6 M10 7.5H10.1 M15 7.5H15.1 M18 10H18.1"]
        }
        AddColor => {
            glyph![line "M10 5A6 6 0 0 0 4 11C4 15 6 18 10 19 M10 5C14 5 17 8 17 11 M7.5 11H7.6 M11 8H11.1", blue "M12 16H22 M17 11V21"]
        }
        SelectionRatio => {
            glyph![line "M4 9V6H8 M11 6H13 M16 6H20V9 M20 15V18H16 M13 18H11 M8 18H4V15", blue "M8 15L16 9"]
        }
        SelectionSize => {
            glyph![line "M8 4H20V16H8Z", blue "M4 5V16 M2 7L4 5L6 7 M2 14L4 16L6 14 M8 20H20 M10 18L8 20L10 22 M18 18L20 20L18 22"]
        }
        BrushCircle => glyph![blue "M20 12A8 8 0 1 1 4 12A8 8 0 1 1 20 12Z"],
        BrushSquare => glyph![blue "M4 4H20V20H4Z"],
        BrushHardness => {
            glyph![line "M20 12A8 8 0 1 1 4 12A8 8 0 1 1 20 12Z", dot "M12 4A8 8 0 0 1 12 20Z"]
        }
        BrushSpacing => {
            glyph![dot "M5 9A2 2 0 1 1 5 13A2 2 0 1 1 5 9Z M12 9A2 2 0 1 1 12 13A2 2 0 1 1 12 9Z M19 9A2 2 0 1 1 19 13A2 2 0 1 1 19 9Z", line "M4 17H20"]
        }
        BrushAntialias => glyph![line "M3 18H8V13H13V8H19", blue "M8 19L20 7"],
        BrushSmoothing => glyph![line "M4 17L8 8L15 16L20 7", blue "M4 17C8 6 12 21 20 7"],
        BrushPressure => glyph![line "M6 19L12 4L18 19Z M12 9V15", blue "M4 21H20"],

        // File, edit, panels and layer management.
        New => glyph![line "M5 3H14L19 8V21H5Z M14 3V8H19", blue "M9 14H15 M12 11V17"],
        Open => {
            glyph![line "M3 18V6Q3 5 4 5H9L11 7H20V10 M3 18Q3 20 5 20H18L22 11H7Z", blue "M10 15H17"]
        }
        Save => {
            glyph![line "M4 3H17L21 7V21H3V4Q3 3 4 3Z M7 3V9H16V3 M7 21V14H17V21", blue "M13 5V7"]
        }
        Print => glyph![line "M7 8V3H17V8 M6 17H3V9H21V17H18 M7 14H17V21H7Z", blue "M16 11H18"],
        Cut => {
            glyph![line "M9 9L20 20 M9 15L20 4 M10 7A3 3 0 1 1 4 7A3 3 0 1 1 10 7Z M10 17A3 3 0 1 1 4 17A3 3 0 1 1 10 17Z"]
        }
        Copy => glyph![line "M16 7H20V21H9V7Z M15 3H4V17 M12 11H17 M12 15H17"],
        Paste => {
            glyph![line "M8 5H4V21H20V5H16 M8 4Q8 3 9 3H15Q16 3 16 4V7H8Z", blue "M8 12H16 M8 16H14"]
        }
        Crop => glyph![line "M7 3V17H21 M3 7H17V21", blue "M10 14L14 10"],
        Deselect => {
            glyph![line "M4 8V4H8 M11 4H13 M16 4H20V8 M4 11V13 M4 16V20H8 M11 20H13 M20 11V13", red "M16 16L21 21 M16 21L21 16"]
        }
        Undo => glyph![line "M9 6L4 11L9 16 M4 11H15Q20 11 20 17"],
        Redo => glyph![line "M15 6L20 11L15 16 M20 11H9Q4 11 4 17"],
        Grid => glyph![line "M4 4H20V20H4Z M9.33 4V20 M14.67 4V20 M4 9.33H20 M4 14.67H20"],
        Rulers => glyph![line "M4 4H9V15H20V20H4Z M4 8H7 M4 12H7 M10 17V20 M15 17V20"],
        Tools => {
            glyph![line "M4 19L15 8L18 11L7 22Z M15 8L18 5L21 8L18 11 M5 3L3 5L8 10L10 8Z", blue "M14 16L18 20L20 18L16 14"]
        }
        History => glyph![line "M3 10A9 9 0 1 1 5 18 M3 5V10H8", blue "M12 7V12L16 14"],
        Layers => glyph![line "M3 8L12 3L21 8L12 13Z M3 12L12 17L21 12 M3 16L12 21L21 16"],
        Colors => glyph![line "M4 4H15V15H4Z", blue "M18 9H20V20H9V18", dot "M7 7H12V12H7Z"],
        FloatWindow => glyph![line "M12 4H4V20H20V12", blue "M13 4H20V11 M20 4L11 13"],
        DockWindow => glyph![line "M12 4H4V20H20V12 M4 15H20", blue "M20 4L12 12 M12 6V12H18"],
        Add => glyph![line "M12 5V19 M5 12H19"],
        Delete => glyph![line "M4 6H20 M9 6V3H15V6 M6 6L7 21H17L18 6 M10 10V17 M14 10V17"],
        Duplicate => glyph![line "M8 8H20V20H8Z M16 4H4V16", blue "M11 14H17 M14 11V17"],
        Up => glyph![line "M6 11L12 5L18 11 M12 5V20"],
        Down => glyph![line "M6 13L12 19L18 13 M12 19V4"],
        Merge => {
            glyph![line "M3 6L12 2L21 6L12 10Z M3 18L12 22L21 18", blue "M12 12V18 M8 15L12 19L16 15"]
        }
        Properties => {
            glyph![line "M4 6H9 M14 6H20 M4 12H13 M18 12H20 M4 18H6 M11 18H20", blue "M9 6A2.5 2.5 0 1 1 14 6A2.5 2.5 0 1 1 9 6Z M13 12A2.5 2.5 0 1 1 18 12A2.5 2.5 0 1 1 13 12Z M6 18A2.5 2.5 0 1 1 11 18A2.5 2.5 0 1 1 6 18Z"]
        }
        Close => glyph![line "M6 6L18 18 M18 6L6 18"],
        FlipHorizontal => {
            glyph![line "M12 3V7 M12 10V14 M12 17V21 M3 17L9 7V17Z", blue "M21 17L15 7V17Z"]
        }
        FlipVertical => {
            glyph![line "M3 12H7 M10 12H14 M17 12H21 M6 9L18 4V9Z", blue "M6 15L18 20V15Z"]
        }
        Rotate => glyph![line "M5 13A7 7 0 1 1 12 20 M3 9L5 13L9 11", blue "M10 8H16V14H10Z"],
        Resize => glyph![line "M11 4H20V13 M4 11V20H13", blue "M5 19L19 5 M5 13V19H11 M13 5H19V11"],
        CanvasSize => glyph![line "M3 4H21V20H3Z M8 8H16V16H8Z", blue "M8 8L5 6 M16 16L19 18"],
        Flatten => {
            glyph![line "M3 7L12 3L21 7L12 11Z M4 21H20", blue "M12 13V18 M8.5 15L12 18.5L15.5 15"]
        }

        // Color and tone adjustments.
        AutoLevel => glyph![line "M4 4V20H20 M7 17L10 12L14 14L19 8", blue "M18 2V6 M16 4H20"],
        BlackWhite => {
            glyph![line "M20 12A8 8 0 1 1 4 12A8 8 0 1 1 20 12Z", solid "M12 4A8 8 0 1 0 12 20Z"]
        }
        BrightnessContrast => {
            glyph![line "M12 3V5 M12 19V21 M3 12H5 M19 12H21 M6 6L7 7 M17 17L18 18 M18 6L17 7 M7 17L6 18 M17 12A5 5 0 1 1 7 12A5 5 0 1 1 17 12Z", dot "M12 7A5 5 0 0 1 12 17Z"]
        }
        Curves => glyph![line "M4 4V20H20", blue "M7 17C8 7 17 18 18 6 M5.8 17H6 M18.5 5.5H18.7"],
        Exposure => glyph![line "M4 4H20V20H4Z M5 19L19 5", blue "M7 9H12 M9.5 6.5V11.5 M13 16H17"],
        HighlightsShadows => {
            glyph![line "M3 16H21 M6 16A6 6 0 0 1 18 16 M12 5V7 M5 8L7 10 M19 8L17 10", blue "M7 20H17"]
        }
        HueSaturation => {
            glyph![line "M12 4C12 4 6 11 6 15A6 6 0 0 0 18 15C18 11 12 4 12 4Z", blue "M9 15Q12 12 15 15 M11 18H12"]
        }
        InvertAlpha => {
            glyph![line "M4 5H20V19H4Z M8 5V19 M12 5V19 M16 5V19 M4 12H20", dot "M4 5H8V12H4Z M8 12H12V19H8Z M12 5H16V12H12Z M16 12H20V19H16Z"]
        }
        InvertColors => glyph![line "M9 4V15H4V4Z M15 9H20V20H9V15", dot "M9 9H15V15H9Z"],
        Levels => {
            glyph![line "M4 18V6 M4 18H20 M8 15V12 M12 15V8 M16 15V5 M20 15V10", blue "M7 21H17 M10 19L7 21 M14 19L17 21"]
        }
        Posterize => {
            glyph![line "M4 20H20 M4 17V12H9V9H14V5H20", blue "M9 12V17 M14 9V17 M20 5V17"]
        }
        Sepia => {
            glyph![line "M4 4H20V20H4Z M4 17L9 11L13 15L16 12L20 17", dot "M8 6A1.6 1.6 0 1 1 8 9.2A1.6 1.6 0 1 1 8 6Z"]
        }
        TemperatureTint => {
            glyph![line "M10 5A2 2 0 0 1 14 5V14A4 4 0 1 1 10 14Z M17 6H20 M17 10H19", blue "M12 8V17 M11.8 17H12.2"]
        }

        // Artistic and blur effects.
        InkSketch => {
            glyph![line "M4 20L7 11L16 4L20 8L13 17Z M4 20L10 14 M16 4L20 3L21 7L20 8", blue "M13 20H21"]
        }
        OilPainting => {
            glyph![line "M4 19L15 6L19 9L10 19Z M15 6L18 3Q20 2 21 4Q22 6 19 9", blue "M3 21H11 M5 16L8 19"]
        }
        PencilSketch => {
            glyph![line "M5 13L15 3L20 8L10 18L4 19Z M12 6L17 11", blue "M8 22L12 20 M13 22L17 20 M18 22L22 20"]
        }
        Bokeh => {
            glyph![line "M14 9A5 5 0 1 1 4 9A5 5 0 1 1 14 9Z M21 16A4 4 0 1 1 13 16A4 4 0 1 1 21 16Z", blue "M5 19H5.5 M19 5H19.5"]
        }
        Fragment => {
            glyph![line "M4 4H10V10H4Z M13 13H19V19H13Z", blue "M14 3H20V9H14Z M3 14H9V20H3Z"]
        }
        GaussianBlur => {
            glyph![line "M3 18C7 18 8 16 9 12C10 7 11 5 12 5C13 5 14 7 15 12C16 16 17 18 21 18", blue "M5 21H19"]
        }
        Median => {
            glyph![line "M5 7H5.1 M12 7H12.1 M19 7H19.1 M5 12H5.1 M19 12H19.1 M5 17H5.1 M12 17H12.1 M19 17H19.1", blue "M12 10A2 2 0 1 1 12 14A2 2 0 1 1 12 10Z"]
        }
        MotionBlur => {
            glyph![line "M3 8H11 M2 12H10 M4 16H11", blue "M21 12A4 4 0 1 1 13 12A4 4 0 1 1 21 12Z"]
        }
        RadialBlur => {
            glyph![line "M5 9A8 8 0 0 1 19 8 M19 7V11H15 M19 15A8 8 0 0 1 5 16 M5 17V13H9", blue "M12 11H12.1"]
        }
        SketchBlur => {
            glyph![line "M4 8L8 5L12 9L16 6L20 8 M4 13L8 10L12 14L16 11L20 13", blue "M4 18C7 15 9 15 12 18Q16 21 20 17"]
        }
        SquareBlur => glyph![line "M4 4H20V20H4Z", blue "M8 8H16V16H8Z"],
        SurfaceBlur => {
            glyph![line "M3 17L9 8L13 13L16 9L21 17Z", blue "M7 20H17 M11 16H11.1 M15 15H15.1"]
        }
        ZoomBlur => {
            glyph![line "M4 4L8 8 M20 4L16 8 M4 20L8 16 M20 20L16 16 M12 3V7 M12 17V21 M3 12H7 M17 12H21", blue "M14 12A2 2 0 1 1 10 12A2 2 0 1 1 14 12Z"]
        }

        // Pixel, distortion and photo effects.
        Quantize => {
            glyph![line "M4 6H20V18H4Z M9.33 6V18 M14.67 6V18", dot "M9.33 6H14.67V18H9.33Z"]
        }
        Bulge => {
            glyph![line "M4 4Q12 1 20 4Q23 12 20 20Q12 23 4 20Q1 12 4 4Z", blue "M12 7V17 M7 12H17 M10 9L12 7L14 9 M10 15L12 17L14 15"]
        }
        Crystalize => {
            glyph![line "M12 2L20 7V17L12 22L4 17V7Z M4 7L12 12L20 7 M12 12V22", blue "M12 2V8L17 11V15"]
        }
        Dents => {
            glyph![line "M4 4H20V20H4Z", blue "M6 8Q10 8 12 11Q14 14 18 11 M6 13Q9 12 12 16Q15 19 18 15"]
        }
        FrostedGlass => {
            glyph![line "M4 4H20V20H4Z", blue "M8 8H8.1 M15 7H15.1 M11.5 11.5H11.6 M17 13H17.1 M8 15H8.1 M13.5 17H13.6"]
        }
        Morphology => {
            glyph![line "M4 11V4H11 M13 4H20V11 M20 13V20H13 M11 20H4V13", blue "M8 8H16V16H8Z M12 10V14 M10 12H14"]
        }
        Pixelate => {
            glyph![line "M4 4H12V12H4Z M4 12H12V20H4Z M12 12H20V20H12Z", dot "M12 4H20V12H12Z"]
        }
        PolarInversion => {
            glyph![line "M12 3A9 9 0 1 1 12 21A9 9 0 1 1 12 3Z M12 5C7 8 7 16 12 19C17 16 17 8 12 5Z", blue "M4 12H20"]
        }
        TileReflection => {
            glyph![line "M4 4H20V20H4Z M12 5V19", blue "M7 8L10 12L7 16Z M17 8L14 12L17 16Z"]
        }
        Twist => {
            glyph![line "M20 10C20 3 10 2 5 7C1 11 4 19 11 20C17 21 21 16 18 12C15 8 9 9 9 13C9 16 13 17 15 14", blue "M20 10L22 7 M20 10L17 7"]
        }
        AddNoise => {
            glyph![line "M4 4H20V20H4Z M8 8H8.1 M14 8H14.1 M8 15H8.1", blue "M12 15H18 M15 12V18"]
        }
        ReduceNoise => {
            glyph![line "M5 5H19 M8 9H8.1 M12 9H12.1 M16 9H16.1 M10 13H10.1 M14 13H14.1 M12 17H12.1", blue "M8 21H16"]
        }
        DropShadow => glyph![blue "M18 8H21V21H8V18", line "M4 4H16V16H4Z"],
        Glow => {
            glyph![line "M16 12A4 4 0 1 1 8 12A4 4 0 1 1 16 12Z", blue "M12 2V5 M12 19V22 M2 12H5 M19 12H22 M5 5L7 7 M17 17L19 19 M19 5L17 7 M7 17L5 19"]
        }
        RedEye => {
            glyph![line "M2.5 12Q7 5 12 5Q17 5 21.5 12Q17 19 12 19Q7 19 2.5 12Z", red "M15 12A3 3 0 1 1 9 12A3 3 0 1 1 15 12Z"]
        }
        Sharpen => glyph![line "M3 19H8L12 4L16 19H21", blue "M12 10V15"],
        SoftenPortrait => {
            glyph![line "M18 19C17 16 15 15 12 15C9 15 7 16 6 19 M16 8A4 4 0 1 1 8 8A4 4 0 1 1 16 8Z", blue "M19 4V8 M17 6H21 M4.5 11V15 M2.5 13H6.5"]
        }
        Straighten => {
            glyph![line "M4 9L18 5L20 14L6 18Z M8 10L9 13 M12 9L13 12 M16 8L17 11", blue "M4 21H20"]
        }
        Vignette => {
            glyph![line "M4 4H20V20H4Z", blue "M17 12A5 4 0 1 1 7 12A5 4 0 1 1 17 12Z", solid "M4 4H10L4 10Z M20 4V10L14 4Z M20 20H14L20 14Z M4 20V14L10 20Z"]
        }

        // Procedural and edge effects.
        Clouds => {
            glyph![line "M6 18A4 4 0 0 1 5 10A6 6 0 0 1 17 9A4.5 4.5 0 1 1 18 18Z", blue "M9 21H16"]
        }
        Julia => {
            glyph![line "M4 14C4 7 10 4 14 6C19 8 19 14 15 16C12 18 8 16 9 12C10 9 14 9 15 12", blue "M17 5L20 7 M20 11H21 M6 18L8 20"]
        }
        Mandelbrot => {
            glyph![line "M8 12C8 7 12 4 16 5C20 6 22 11 19 16C16 21 11 20 8 16 M8 12C5 9 2 10 2 13C2 16 5 18 8 16Z", blue "M14 8Q18 7 18 12"]
        }
        Turbulence => {
            glyph![line "M3 7C6 2 9 12 13 7S19 3 21 6 M3 18C7 13 9 23 13 18S19 14 21 17", blue "M3 13C6 8 9 18 13 13S19 9 21 12"]
        }
        EdgeDetect => {
            glyph![line "M3 8V4H7 M17 4H21V8 M21 16V20H17 M7 20H3V16", blue "M6 16L10 9L13 13L16 7L18 10"]
        }
        Emboss => glyph![line "M4 4H20V20H4Z M7 15L12 8L17 15Z", blue "M10 16L12 13L14 16"],
        Outline => glyph![line "M12 3L21 12L12 21L3 12Z", blue "M12 8L16 12L12 16L8 12Z"],
        Relief => glyph![line "M3 19L9 10L13 15L17 6L22 19Z", blue "M9 10L10 19 M17 6L18 19"],
    }
}
