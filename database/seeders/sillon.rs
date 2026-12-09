use laravel::db::seeder;
use laravel::model::create;

use super::demo_email;
use crate::models::{Follow, Playlist, Track, User};

#[seeder]
pub async fn sillon() -> laravel::Result<()> {
    // Toi : l'utilisateur créé par database(). On le retrouve par son e-mail.
    let email = demo_email();
    let Some(me) = User::first_where(User::email.eq(&email)).await? else {
        return Ok(());
    };

    // Un deuxième utilisateur fictif (la factory invente l'e-mail et le reste).
    let marc = create!(User::factory() { name: "Marc" }).await?;

    // Tu suis Marc : un abonnement à sens unique.
    create!(Follow {
        follower_id: me.id,
        followed_id: marc.id
    })
    .await?;

    // Une playlist qui t'appartient, avec deux titres.
    let playlist = create!(Playlist {
        user: &me,
        title: "Découvertes de décembre"
    })
    .await?;
    let t1 = create!(Track {
        title: "Titre d'essai 1",
        artist_name: "Artiste émergent"
    })
    .await?;
    let t2 = create!(Track {
        title: "Titre d'essai 2",
        artist_name: "Autre artiste"
    })
    .await?;
    playlist.tracks().attach(&t1).await?;
    playlist.tracks().attach(&t2).await?;

    Ok(())
}
