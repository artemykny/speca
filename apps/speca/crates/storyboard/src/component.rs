pub use gpui::IntoElement;
pub use strum::{VariantArray, VariantNames};

/// Iterate over a choice editor's values and labels in display order.
pub fn options<T: Copy + VariantArray + VariantNames>() -> impl Iterator<Item = (T, &'static str)> {
    <T as VariantArray>::VARIANTS
        .iter()
        .copied()
        .zip(<T as VariantNames>::VARIANTS.iter().copied())
}

// Keep the inspector and the keys used by comparison and reload in sentence case.
pub const fn field_name(field: &str) -> &str {
    if matches!(field.as_bytes(), [b'r', b'#', ..]) {
        field.split_at(2).1
    } else {
        field
    }
}

pub const fn label<const N: usize>(field: &str) -> [u8; N] {
    let mut name = [0; N];
    let mut i = 0;
    while i < N {
        let c = field.as_bytes()[i];
        name[i] = match (i, c) {
            (0, _) => c.to_ascii_uppercase(),
            (_, b'_') => b' ',
            _ => c,
        };
        i += 1;
    }
    name
}

/// Register a playground from typed defaults. Each field is bound to the
/// current editor value inside the render closure. Booleans become toggles.
/// For choices, derive `strum::VariantNames` and `strum::VariantArray` on a
/// fieldless enum and use `Enum::Variant` as the default.
///
/// Use `text("Save")` for a string, `number(25, 0, 100)` for a bounded integer,
/// or `choice(&["Draft", "Ready"], 0)` for an index into a list of labels.
/// A slot such as `slot("Button" { "Label" => "Save" }, "Badge", "None")`
/// renders the selected story with optional property overrides. In presets,
/// use `number(50)`, `choice("Ready")` or `slot("Badge")` to reuse the
/// playground's bounds, options and child definitions.
///
/// Append a preset like `"Error" => props(invalid: true)` to change only
/// those inputs. Use `state(initial)` to seed a local model retrieved with
/// [`crate::Host::state`], or name a separate preview as in [`crate::view!`].
/// With extra cases the first tab is called Playground unless you give
/// the render closure a label.
#[macro_export]
macro_rules! component {
    (
        $name:expr, $icon:expr, $description:expr,
        { $($field:ident : $default:ident $(::$variant:ident)? $(($($args:tt)*))?),* $(,)? },
        $($first:literal =>)? |$host:ident, $window:pat_param, $cx:pat_param| $body:expr
        $(, $case:literal => $($preview:ident)::+ $(($($input:tt)*))?)* $(,)?
    ) => {{
        // Presets are type-checked against the declared defaults before erasure.
        #[allow(dead_code)]
        struct Props {
            $($field: $crate::component!(@type $default $(::$variant)? $(($($args)*))?)),*
        }
        impl Props {
            #[allow(dead_code)]
            const DEFAULT: Self = Self {
                $($field: $crate::component!(@default $default $(::$variant)? $(($($args)*))?)),*
            };
        }
        $crate::Story::component($name, $icon, $description, |$host, window, cx| {
            $(let $field = $crate::component!(
                @read $host, window, cx, $field, $default $(::$variant)? $(($($args)*))?
            );)*
            let ($window, $cx) = (window, cx);
            $crate::component::IntoElement::into_any_element($body)
        })
        .controls(&[$($crate::component!(@control $field, $default $(::$variant)? $(($($args)*))?)),*])
        .examples(
            $crate::component!(@cases $($first)?; $($case),*),
            &[$($crate::component!(@example $($preview)::+ $(($($input)*))?)),*],
        )
    }};
    (@cases ;) => { &[] };
    (@cases ; $($case:literal),+) => { &["Playground", $($case),+] };
    (@cases $first:literal; $($case:literal),*) => { &[$first, $($case),*] };
    (@type $default:ident) => { bool };
    (@type $ty:ident::$variant:ident) => { $ty };
    (@type text($($args:tt)*)) => { &'static str };
    (@type number($($args:tt)*)) => { i32 };
    (@type choice($($args:tt)*)) => { usize };
    (@type slot($($args:tt)*)) => { () };
    (@default $default:ident $(::$variant:ident)?) => { $default $(::$variant)? };
    (@default text($text:expr $(,)?)) => { $text };
    (@default number($value:expr $(, $min:expr, $max:expr)? $(,)?)) => { $value };
    (@default choice($options:expr, $index:expr $(,)?)) => { $index };
    (@default choice($label:literal)) => { 0usize };
    (@default slot($($args:tt)*)) => { () };
    (@example props($($key:ident: $value:ident $(::$variant:ident)? $(($($args:tt)*))?),+ $(,)?)) => {{
        // A preset may override all fields or just a subset.
        #[allow(clippy::needless_update)]
        const _: Props = Props {
            $($key: $crate::component!(@default $value $(::$variant)? $(($($args)*))?),)+
            ..Props::DEFAULT
        };
        $crate::Example::Preset(&[$($crate::component!(@control $key, $value $(::$variant)? $(($($args)*))?)),+])
    }};
    (@example state($initial:expr $(,)?)) => {
        $crate::Example::Render(|host, window, cx| {
            $crate::Host::state_with(host, cx, || $initial);
            (host.story.definition.render)(host, window, cx)
        })
    };
    (@example $($preview:ident)::+ $(($($input:expr),* $(,)?))?) => {
        $crate::Example::Render(|host, window, cx| $($preview)::+(host, window, cx $($(, $input)*)?))
    };
    (@label $field:ident) => {{
        const NAME: &str = $crate::component::field_name(stringify!($field));
        const LABEL: &[u8] = &$crate::component::label::<{ NAME.len() }>(NAME);
        const {
            match ::std::str::from_utf8(LABEL) {
                Ok(label) => label,
                Err(_) => panic!("Invalid property name"),
            }
        }
    }};
    (@control $field:ident, $default:ident) => {
        $crate::Control::Toggle($crate::component!(@label $field), $default)
    };
    (@control $field:ident, text($text:expr $(,)?)) => {
        $crate::Control::Text($crate::component!(@label $field), $text)
    };
    (@control $field:ident, number($value:expr $(,)?)) => {
        $crate::Control::Number($crate::component!(@label $field), $value, i32::MIN, i32::MAX)
    };
    (@control $field:ident, number($value:expr, $min:expr, $max:expr $(,)?)) => {{
        const _: () = assert!($min <= $value && $value <= $max);
        $crate::Control::Number($crate::component!(@label $field), $value, $min, $max)
    }};
    (@control $field:ident, choice($label:literal)) => {
        $crate::Control::Choice($crate::component!(@label $field), &[$label], 0)
    };
    (@control $field:ident, choice($options:expr, $index:expr $(,)?)) => {{
        const _: () = assert!($index < ($options).len());
        $crate::Control::Choice($crate::component!(@label $field), $options, $index)
    }};
    (@control $field:ident, slot($($story:literal $({$($prop:literal => $value:expr),* $(,)?})?),+ $(,)?)) => {
        $crate::Control::Slot(
            $crate::component!(@label $field),
            &[$($story),+],
            &[$(&[$($(($prop, $value)),*)?]),+],
        )
    };
    (@control $field:ident, $ty:ident::$variant:ident) => {{
        const VALUES: &[$ty] = <$ty as $crate::component::VariantArray>::VARIANTS;
        const LABELS: &[&str] = <$ty as $crate::component::VariantNames>::VARIANTS;
        const DEFAULT: usize = {
            assert!(VALUES.len() == LABELS.len());
            let mut i = 0;
            while !matches!(VALUES[i], $ty::$variant) {
                i += 1;
            }
            i
        };
        $crate::Control::Choice($crate::component!(@label $field), LABELS, DEFAULT)
    }};
    (@read $host:ident, $window:ident, $cx:ident, $field:ident, $default:ident) => {
        $crate::Host::enabled($host, $crate::component!(@label $field))
    };
    (@read $host:ident, $window:ident, $cx:ident, $field:ident, text($($args:tt)*)) => {
        $host.text($crate::component!(@label $field))
    };
    (@read $host:ident, $window:ident, $cx:ident, $field:ident, number($($args:tt)*)) => {
        $host.number($crate::component!(@label $field))
    };
    (@read $host:ident, $window:ident, $cx:ident, $field:ident, choice($($args:tt)*)) => {
        $crate::Host::value($host, $crate::component!(@label $field))
    };
    (@read $host:ident, $window:ident, $cx:ident, $field:ident, slot($($args:tt)*)) => {
        $host.slot($crate::component!(@label $field), $window, $cx)
    };
    (@read $host:ident, $window:ident, $cx:ident, $field:ident, $ty:ident::$variant:ident) => {
        <$ty as $crate::component::VariantArray>::VARIANTS[
            $crate::Host::value($host, $crate::component!(@label $field))
        ]
    };
}

/// Log a callback in Actions and optionally update a local property.
/// Use `mock!(cx, on_click)` for a log alone or append a binding such as
/// `=> toggle(checked)`, `=> set(expanded)`, `=> select(slide)` or `mock!(cx, on_change => text(label))`.
#[macro_export]
macro_rules! mock {
    ($cx:expr, $callback:ident $(,)?) => {
        $cx.listener(|host, _, _, cx| {
            $crate::Host::log(host, stringify!($callback));
            cx.notify();
        })
    };
    // Count characters rather than putting the contents of an input into Actions.
    ($cx:expr, on_change => text($field:ident) $(,)?) => {
        $cx.listener(|host, text: &String, _, cx| {
            host.story.set_text($crate::component!(@label $field), text.clone());
            $crate::Host::log(host, format!("Edited · {} characters", text.chars().count()));
            cx.notify();
        })
    };
    ($cx:expr, $callback:ident => $binding:ident($field:ident) $(,)?) => {
        $cx.listener(|host, event, _, cx| {
            let key = $crate::component!(@label $field);
            let value = $crate::mock!(@update $binding, host, key, event);
            $crate::Host::log(host, format!("{}({} = {})", stringify!($callback), key, value));
            cx.notify();
        })
    };
    (@update select, $host:ident, $key:ident, $event:ident) => {{
        let value: usize = *$event;
        $crate::Host::set($host, $key, value);
        value
    }};
    (@update toggle, $host:ident, $key:ident, $event:ident) => {{
        let _ = $event;
        let value = !$crate::Host::enabled($host, $key);
        $crate::Host::set($host, $key, usize::from(value));
        value
    }};
    (@update set, $host:ident, $key:ident, $event:ident) => {{
        let value: bool = *$event;
        $crate::Host::set($host, $key, usize::from(value));
        value
    }};
}
