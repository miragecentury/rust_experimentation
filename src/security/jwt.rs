use cookie::time::Duration;
use cookie::{Cookie, SameSite};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// HttpOnly session cookie name shared by POST `/api/users` and WebSocket auth.
pub const AUTH_COOKIE_NAME: &str = "access_token";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JwtClaims {
    pub sub: String,
    pub exp: usize,
    pub iat: Option<usize>,
    pub iss: Option<String>,
    pub aud: Option<String>,
}

#[derive(Clone)]
pub struct JwtIssuer {
    encoding_key: EncodingKey,
    issuer: Option<String>,
    audience: Option<String>,
    ttl_secs: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum JwtIssueError {
    #[error("failed to encode jwt")]
    Encode(#[from] jsonwebtoken::errors::Error),
    #[error("system clock before unix epoch")]
    Clock,
}

impl JwtIssuer {
    pub fn from_secret(
        secret: &str,
        issuer: Option<&str>,
        audience: Option<&str>,
        ttl_secs: u64,
    ) -> Self {
        Self {
            encoding_key: EncodingKey::from_secret(secret.as_bytes()),
            issuer: issuer.map(String::from),
            audience: audience.map(String::from),
            ttl_secs,
        }
    }

    pub fn issue_for_user(&self, user_id: Uuid) -> Result<String, JwtIssueError> {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(|_| JwtIssueError::Clock)?
            .as_secs() as usize;
        let exp = now.saturating_add(self.ttl_secs as usize);
        let claims = JwtClaims {
            sub: user_id.to_string(),
            exp,
            iat: Some(now),
            iss: self.issuer.clone(),
            aud: self.audience.clone(),
        };
        encode(&Header::default(), &claims, &self.encoding_key).map_err(Into::into)
    }

    pub fn ttl_secs(&self) -> u64 {
        self.ttl_secs
    }
}

#[derive(Clone)]
pub struct JwtValidator {
    decoding_key: DecodingKey,
    validation: Validation,
}

#[derive(Debug, thiserror::Error)]
pub enum JwtError {
    #[error("missing auth token")]
    MissingToken,
    #[error("invalid auth token")]
    InvalidToken,
    #[error("invalid user id in token")]
    InvalidSubject,
}

impl JwtValidator {
    pub fn from_secret(
        secret: &str,
        issuer: Option<&str>,
        audience: Option<&str>,
    ) -> Self {
        let mut validation = Validation::new(Algorithm::HS256);
        if let Some(issuer) = issuer {
            validation.set_issuer(&[issuer]);
        }
        if let Some(audience) = audience {
            validation.set_audience(&[audience]);
        }
        Self {
            decoding_key: DecodingKey::from_secret(secret.as_bytes()),
            validation,
        }
    }

    pub fn validate_token(&self, token: &str) -> Result<Uuid, JwtError> {
        let token = token.trim();
        if token.is_empty() {
            return Err(JwtError::MissingToken);
        }
        let data = decode::<JwtClaims>(token, &self.decoding_key, &self.validation)
            .map_err(|_| JwtError::InvalidToken)?;
        Uuid::parse_str(&data.claims.sub).map_err(|_| JwtError::InvalidSubject)
    }

    pub fn validate_bearer(&self, authorization: Option<&str>) -> Result<Uuid, JwtError> {
        let token = extract_bearer_token(authorization).ok_or(JwtError::MissingToken)?;
        self.validate_token(token)
    }
}

fn extract_bearer_token(value: Option<&str>) -> Option<&str> {
    let value = value?;
    let mut parts = value.splitn(2, ' ');
    let kind = parts.next()?;
    let token = parts.next()?;
    if kind.eq_ignore_ascii_case("bearer") && !token.is_empty() {
        Some(token)
    } else {
        None
    }
}

/// `Set-Cookie` header value for the auth JWT (HttpOnly, `Path=/`, `SameSite=Lax`).
pub fn build_auth_set_cookie(jwt: &str, max_age_secs: u64, secure: bool) -> String {
    let mut builder = Cookie::build((AUTH_COOKIE_NAME, jwt))
        .path("/")
        .http_only(true)
        .same_site(SameSite::Lax)
        .max_age(Duration::seconds(max_age_secs as i64));
    if secure {
        builder = builder.secure(true);
    }
    builder.build().to_string()
}

/// Reads the first cookie value matching `name` from a raw `Cookie` header value.
pub fn jwt_from_cookie_header<'a>(cookie_header: &'a str, name: &str) -> Option<&'a str> {
    for part in cookie_header.split(';') {
        let part = part.trim_start();
        let (k, v) = part.split_once('=')?;
        if k.trim() == name {
            return Some(v.trim());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use jsonwebtoken::{encode, EncodingKey, Header};

    use super::*;

    #[test]
    fn validates_valid_token() {
        let now = 2_000_000_000usize;
        let secret = "test-secret";
        let token = encode(
            &Header::default(),
            &JwtClaims {
                sub: Uuid::new_v4().to_string(),
                exp: now + 3600,
                iat: Some(now),
                iss: None,
                aud: None,
            },
            &EncodingKey::from_secret(secret.as_bytes()),
        )
        .expect("token should encode");

        let validator = JwtValidator::from_secret(secret, None, None);
        let user_id = validator
            .validate_bearer(Some(&format!("Bearer {token}")))
            .expect("token should validate");
        assert_ne!(user_id, Uuid::nil());
    }

    #[test]
    fn validate_token_accepts_raw_jwt() {
        let secret = "s";
        let user_id = Uuid::new_v4();
        let issuer = JwtIssuer::from_secret(secret, None, None, 3600);
        let token = issuer.issue_for_user(user_id).expect("issue");
        let validator = JwtValidator::from_secret(secret, None, None);
        assert_eq!(validator.validate_token(&token).expect("valid"), user_id);
    }

    #[test]
    fn jwt_from_cookie_header_parses_access_token() {
        let jwt = "a.b.c";
        let raw = format!("other=1; {}={}; x=y", AUTH_COOKIE_NAME, jwt);
        assert_eq!(jwt_from_cookie_header(&raw, AUTH_COOKIE_NAME), Some(jwt));
    }

    #[test]
    fn issuer_token_in_cookie_header_validates() {
        let secret = "cookie-roundtrip-secret";
        let user_id = Uuid::new_v4();
        let issuer = JwtIssuer::from_secret(secret, None, None, 7200);
        let token = issuer.issue_for_user(user_id).expect("issue");
        let raw = format!("unrelated=1; {}={}", AUTH_COOKIE_NAME, token);
        let extracted = jwt_from_cookie_header(&raw, AUTH_COOKIE_NAME).expect("parse cookie");
        let validator = JwtValidator::from_secret(secret, None, None);
        assert_eq!(
            validator.validate_token(extracted).expect("valid jwt"),
            user_id
        );
    }

    #[test]
    fn jwt_validator_rejects_missing_token() {
        let validator = JwtValidator::from_secret("test-secret", None, None);
        let result = validator.validate_bearer(None);
        assert!(matches!(result, Err(JwtError::MissingToken)));
    }
}
