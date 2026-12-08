// @generated automatically by Diesel CLI.

diesel::table! {
    current_resource_version (id) {
        id -> Integer,
        version -> Text,
        timestamp -> BigInt,
    }
}

diesel::table! {
    items (id) {
        id -> Text,
        name -> Text,
        rarity -> Integer,
        item_type -> Text,
        icon_path -> Text,
    }
}

diesel::table! {
    pulls (id) {
        id -> Integer,
        item_id -> Text,
        obtained_at -> Timestamp,
    }
}

diesel::joinable!(pulls -> items (item_id));

diesel::allow_tables_to_appear_in_same_query!(current_resource_version, items, pulls,);
