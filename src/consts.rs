use const_format::formatcp;

#[macro_export]
macro_rules! def_consts {
    ($($name: ident = $value: expr),+ $(,)?) => {
        $(
            pub const $name: &str = $value;
        )+
    };
}

const BANNER_ART: &str = formatcp!(
    r#"
  _                     
 | |                    
 | |___ _ __  _ __ ___  
 | / __| '_ \| '_ ` _ \ 
 | \__ \ |_) | | | | | |
 |_|___/ .__/|_| |_| |_|    {APP_VERSION}
       | |              
       |_|              "#
);

def_consts!(
    APP_NAME = "lspm",
    APP_VERSION = "0.3.0 beta",
    APP_DESC = "A standalone, cross-platform package manager for LSP and DAP servers, linters, and formatters.",
    BANNER = BANNER_ART,
);
