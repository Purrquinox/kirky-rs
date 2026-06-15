use crate::client::KirkyClient;
use crate::error::Result;
use crate::models::auth::{
    AppleSignInRequest, AppleSignInResponse, AppleUser, GithubAuthorizeResponse,
    GithubCallbackRequest, GithubCallbackResponse, LoginRequest, LoginResponse, MessageResponse,
    SignupRequest, SignupResponse,
};

pub struct AuthClient<'a> {
    pub(crate) client: &'a KirkyClient,
}

impl<'a> AuthClient<'a> {
    pub async fn signup(
        &self,
        email: impl Into<String>,
        password: impl Into<String>,
        username: impl Into<String>,
    ) -> Result<SignupResponse> {
        let body = SignupRequest {
            email: email.into(),
            password: password.into(),
            username: username.into(),
        };
        let resp: SignupResponse = self
            .client
            .execute(
                self.client
                    .http
                    .post(self.client.auth_url_for("/auth/signup"))
                    .json(&body),
            )
            .await?;
        self.client
            .set_tokens(&resp.access_token, &resp.refresh_token)
            .await;
        Ok(resp)
    }

    /// Sign in with email and password. Stores the returned tokens on the client automatically.
    pub async fn login(
        &self,
        email: impl Into<String>,
        password: impl Into<String>,
    ) -> Result<LoginResponse> {
        let body = LoginRequest {
            email: email.into(),
            password: password.into(),
        };
        let resp: LoginResponse = self
            .client
            .execute(
                self.client
                    .http
                    .post(self.client.auth_url_for("/auth/login"))
                    .json(&body),
            )
            .await?;
        self.client
            .set_tokens(&resp.access_token, &resp.refresh_token)
            .await;
        Ok(resp)
    }

    /// Sign in with Apple identity token. Pass `user` only on first sign-in.
    pub async fn apple_sign_in(
        &self,
        identity_token: impl Into<String>,
        first_name: Option<String>,
        last_name: Option<String>,
    ) -> Result<AppleSignInResponse> {
        let user = if first_name.is_some() || last_name.is_some() {
            Some(AppleUser {
                first_name,
                last_name,
            })
        } else {
            None
        };
        let body = AppleSignInRequest {
            identity_token: identity_token.into(),
            user,
        };
        let resp: AppleSignInResponse = self
            .client
            .execute(
                self.client
                    .http
                    .post(self.client.auth_url_for("/auth/apple"))
                    .json(&body),
            )
            .await?;
        self.client
            .set_tokens(&resp.access_token, &resp.refresh_token)
            .await;
        Ok(resp)
    }

    /// Get the GitHub OAuth authorization URL and CSRF state token.
    /// Redirect the user to the returned `url`, then call `github_callback`.
    pub async fn github_authorize(&self) -> Result<GithubAuthorizeResponse> {
        self.client
            .execute(
                self.client
                    .http
                    .get(self.client.auth_url_for("/auth/github/authorize")),
            )
            .await
    }

    /// Exchange a GitHub authorization code for Kirky tokens.
    /// Stores the returned tokens on the client automatically.
    pub async fn github_callback(
        &self,
        code: impl Into<String>,
        state: impl Into<String>,
    ) -> Result<GithubCallbackResponse> {
        let body = GithubCallbackRequest {
            code: code.into(),
            state: state.into(),
        };
        let resp: GithubCallbackResponse = self
            .client
            .execute(
                self.client
                    .http
                    .post(self.client.auth_url_for("/auth/github/callback"))
                    .json(&body),
            )
            .await?;
        self.client
            .set_tokens(&resp.access_token, &resp.refresh_token)
            .await;
        Ok(resp)
    }

    /// Revoke the refresh token and clear stored tokens.
    pub async fn logout(&self) -> Result<MessageResponse> {
        let refresh_token = self
            .client
            .tokens
            .read()
            .await
            .refresh_token
            .clone()
            .unwrap_or_default();

        let resp = self
            .client
            .execute(
                self.client
                    .http
                    .post(self.client.auth_url_for("/auth/logout"))
                    .json(&serde_json::json!({ "refreshToken": refresh_token })),
            )
            .await?;

        self.client.clear_tokens().await;
        Ok(resp)
    }

    /// Send a password reset email. Always returns success regardless of whether the
    /// email is registered (prevents user enumeration).
    pub async fn forgot_password(&self, email: impl Into<String>) -> Result<MessageResponse> {
        self.client
            .execute(
                self.client
                    .http
                    .post(self.client.auth_url_for("/auth/forgot-password"))
                    .json(&serde_json::json!({ "email": email.into() })),
            )
            .await
    }
}
