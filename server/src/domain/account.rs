mod role;
use role::Role;

pub struct Account {
    pub username: string,
    pub password: string,
    pub peran: Role
}
