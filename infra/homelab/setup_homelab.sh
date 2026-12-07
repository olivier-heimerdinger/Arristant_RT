#!/usr/bin/env bash
set -euo pipefail

# Script d'installation clé-en-main d'Assistant R.T. + Authelia dédié sur serveur homelab Docker/Traefik
# Usage : ./infra/homelab/setup_homelab.sh

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ENV_FILE="${SCRIPT_DIR}/.env.homelab"
AUTHELIA_DIR="${SCRIPT_DIR}/authelia"

HOST="rt.nshotech.at"
AUTHELIA_HOST="auth-rt.nshotech.at"
ROOT_DOMAIN="nshotech.at"

mkdir -p "${AUTHELIA_DIR}"

if [ ! -f "${ENV_FILE}" ]; then
  echo "==> Génération des secrets aléatoires dans ${ENV_FILE}..."
  PG_PASS="$(openssl rand -hex 24)"
  MEILI_KEY="$(openssl rand -hex 24)"
  RUSTFS_KEY="$(openssl rand -hex 24)"
  JWT_SECRET="$(openssl rand -hex 32)"
  SESSION_SECRET="$(openssl rand -hex 32)"
  ENC_KEY="$(openssl rand -hex 32)"

  cat > "${ENV_FILE}" <<EOF
HOST=${HOST}
AUTHELIA_HOST=${AUTHELIA_HOST}
POSTGRES_DB=assistant_rt
POSTGRES_USER=assistant_rt
POSTGRES_PASSWORD=${PG_PASS}
MEILI_MASTER_KEY=${MEILI_KEY}
RUSTFS_ACCESS_KEY=assistant_rt
RUSTFS_SECRET_KEY=${RUSTFS_KEY}
AUTHELIA_JWT_SECRET=${JWT_SECRET}
AUTHELIA_SESSION_SECRET=${SESSION_SECRET}
AUTHELIA_STORAGE_ENCRYPTION_KEY=${ENC_KEY}
RUST_LOG=info
STT_PROVIDER=whisper (self-hosted)
AI_PROVIDER=ollama (local)
OLLAMA_MODEL=llama3.2
EOF
  chmod 600 "${ENV_FILE}"
fi

if [ ! -f "${AUTHELIA_DIR}/configuration.yml" ]; then
  echo "==> Création de ${AUTHELIA_DIR}/configuration.yml..."
  cat > "${AUTHELIA_DIR}/configuration.yml" <<EOF
theme: auto
server:
  address: 'tcp://0.0.0.0:9091'

log:
  level: info

authentication_backend:
  file:
    path: /config/users_database.yml

session:
  name: authelia_rt_session
  cookies:
    - domain: '${ROOT_DOMAIN}'
      authelia_url: 'https://${AUTHELIA_HOST}'
      default_redirection_url: 'https://${HOST}'

storage:
  local:
    path: /config/db.sqlite3

notifier:
  filesystem:
    filename: /config/notification.txt

access_control:
  default_policy: deny
  rules:
    - domain: '${HOST}'
      policy: one_factor
EOF
fi

if [ ! -f "${AUTHELIA_DIR}/users_database.yml" ]; then
  echo "==> Création du compte administrateur R.T. pour Authelia..."
  read -r -p "Identifiant admin Authelia [olivier] : " ADMIN_USER
  ADMIN_USER="${ADMIN_USER:-olivier}"
  read -r -p "Email admin [olivier.heimerdinger@gmail.com] : " ADMIN_EMAIL
  ADMIN_EMAIL="${ADMIN_EMAIL:-olivier.heimerdinger@gmail.com}"
  read -r -s -p "Mot de passe admin Authelia : " ADMIN_PASS
  echo ""

  HASH="$(docker run --rm docker.io/authelia/authelia:4.38 authelia crypto hash generate argon2 --password "${ADMIN_PASS}" | awk '/Digest:/ {print $2}')"

  cat > "${AUTHELIA_DIR}/users_database.yml" <<EOF
users:
  ${ADMIN_USER}:
    disabled: false
    displayname: "Responsable Technique"
    password: "${HASH}"
    email: "${ADMIN_EMAIL}"
    groups:
      - admins
      - rt
EOF
  chmod 600 "${AUTHELIA_DIR}/users_database.yml"
fi

echo "==> Lancement de la stack Docker (Authelia + Assistant R.T. + PostgreSQL + Meilisearch + RustFS)..."
docker compose -f "${SCRIPT_DIR}/compose.homelab.yml" --env-file "${ENV_FILE}" up -d --build

echo ""
echo "✅ Déploiement terminé !"
echo "   - Portail Authelia : https://${AUTHELIA_HOST}"
echo "   - Assistant R.T.   : https://${HOST}"
echo ""
echo "Pour ajouter un invité plus tard, ajoutez un bloc dans ${AUTHELIA_DIR}/users_database.yml (sans groupe admins/rt) et relancez : docker restart assistant_rt_authelia"
