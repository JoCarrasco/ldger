use uuid::Uuid;

#[derive(Debug)] // Allows you to print the struct for debugging
pub struct Account {
    pub id: Uuid,
    pub name: String,
}

// Generally, you don't need a wrapper struct for a list, 
// but if you want one, use a Vec:
pub struct AccountList {
    pub data: Vec<Account>,
}