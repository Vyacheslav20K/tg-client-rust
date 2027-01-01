let mut about = String::new();
        if let Ok(tl::enums::users::UserFull::Full(full)) = client
            .invoke(&tl::functions::users::GetFullUser {
                id: tl::enums::InputUser::UserSelf,
            })
            .await
        {
            about = full.full_user.about.unwrap_or_default();
        }