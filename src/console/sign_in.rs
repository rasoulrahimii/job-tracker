use laravel::console::{Console, command};

use crate::models::User;

/// Turn sign-in off by removing the owner account and its passkeys. Use this if you are locked out.
#[command("sign-in:disable")]
pub async fn disable_sign_in(
    /// Don't ask for confirmation.
    #[arg(long)]
    force: bool,
    console: &mut Console,
) -> laravel::Result<u8> {
    if !User::is_registered().await? {
        console.info("Sign-in is already off.");

        return Ok(0);
    }

    if !force
        && !console
            .confirm("Remove the account and its passkeys? The tracker will be open to anyone who can reach it.")
            .default(false)
            .await?
    {
        return Ok(1);
    }

    User::query().delete().await?;

    console.success("Sign-in is off. Set a new password under Settings → Sign-in.");

    Ok(0)
}
