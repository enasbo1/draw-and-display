#[macro_export]
macro_rules! transform_targets {
    ($transformType:ty, $name:ident { $($variant:ident($ty:ty)),+ $(,)? }) => {
        #[derive(Clone, Copy, Debug)]
        pub enum $name {
            $($variant($ty)),+
        }

        // Conversions : t.transform(v.into())
        $(
            impl From<$ty> for $name {
                fn from(v: $ty) -> Self { Self::$variant(v) }
            }
        )+

        $(
            impl TryFrom<$name> for $ty {
                type Error = $name;   // on rend l'enum d'origine en cas d'échec

                #[allow(unreachable_patterns)]
                fn try_from(v: $name) -> Result<Self, Self::Error> {
                    match v {
                        $name::$variant(x) => Ok(x),
                        autre => Err(autre),
                    }
                }
            }
        )+

        // Un transform qui sait traiter toutes les variantes sait traiter l'enum
        impl Transform<$name> for $transformType
        where
            $transformType: Copy $(+ Transform<$ty>)+,
        {
            fn transform(&self, value: $name) -> $name {
                match value {
                    $(
                        $name::$variant(v) =>
                            $name::$variant(self.transform(v)),
                    )+
                }
            }
        }
    };
}