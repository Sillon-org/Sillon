use laravel::auth::Auth;
use laravel::auth::social::{self, Provider};
use laravel::model::update;
use laravel::prelude::*;

use crate::models::User;

pub async fn redirect(Params(provider): Params<Provider>) -> laravel::Result<Redirect> {
    social::redirect(provider)
}

pub async fn callback(Params(provider): Params<Provider>, auth: Auth<User>) -> laravel::Result<Redirect> {
    let profile = match social::user(provider).await {
        Ok(profile) => profile,
        Err(social::Error::Denied) => return Ok(Redirect::to("/")),
        Err(error) => return Err(error.into()),
    };

    // Pas d'inscription : on ne retrouve que les comptes déjà seedés.
    let Some(mut user) = find_user(&profile).await? else {
        return Ok(Redirect::to("/"));
    };

    auth.login(&user).remember(true).await?;
    update!(user {
        spotify_token: profile.token
    })
    .await?;

    Ok(Redirect::to("/sillon"))
}

// 1) déjà lié à ce compte Spotify ? 2) sinon, même e-mail qu'un utilisateur existant ?
async fn find_user(profile: &social::User) -> laravel::Result<Option<User>> {
    let linked = User::first_where(User::provider.eq("spotify") & User::provider_id.eq(&profile.id)).await?;

    if linked.is_some() {
        return Ok(linked);
    }

    let Some(email) = profile.verified_email() else {
        return Ok(None);
    };
    let Some(mut user) = User::first_where(User::email.eq(email)).await? else {
        return Ok(None);
    };

    update!(user {
        provider: "spotify",
        provider_id: &profile.id
    })
    .await?;
    Ok(Some(user))
}
