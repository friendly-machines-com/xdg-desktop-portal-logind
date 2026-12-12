//! Public XDG Inhibit flags for the portal examples, not logind lock names.

pub const LOGOUT: u32 = 1;
pub const SLEEP: u32 = 4;
pub const IDLE: u32 = 8;

pub fn portal_flags(types: &str) -> Result<u32, String> {
    let mut flags = 0;
    for name in types.split(':') {
        let flag = match name {
            "logout" => LOGOUT,
            "sleep" => SLEEP,
            "idle" => IDLE,
            _ => return Err(format!("unsupported inhibitor type: {name:?}")),
        };
        if flags & flag != 0 {
            return Err(format!("duplicate inhibitor type: {name}"));
        }
        flags |= flag;
    }
    Ok(flags)
}
