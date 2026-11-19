CREATE TABLE IF NOT EXISTS approved_users (
    email text NOT NULL PRIMARY KEY,
    initial_role integer NOT NULL DEFAULT(public.f_user_role_regular()),
    creator_id uuid
);

INSERT INTO approved_users (email, initial_role, creator_id)
  SELECT email, user_role, creator_id FROM users;
