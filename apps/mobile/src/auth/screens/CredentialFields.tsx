import { useRef } from "react";
import type { TextInput } from "react-native";
import { useTranslation } from "react-i18next";
import { Field } from "@/kit";

interface CredentialFieldsProps {
  username: string;
  password: string;
  onUsername: (text: string) => void;
  onPassword: (text: string) => void;
  onSubmit: () => void;
  /** On tape le mot de passe : la mascotte ferme les yeux. */
  onSecret: (typing: boolean) => void;
  editable: boolean;
  /** Une aide sous le mot de passe (un compte Jellyfin peut n'en avoir aucun). */
  passwordHelp?: string;
  placeholders: { username: string; password: string };
  passwordRef?: React.RefObject<TextInput | null>;
}

/** Le nom et le mot de passe, reconnus par le trousseau du téléphone : la même paire partout où l'on se connecte. */
export function CredentialFields({
  username, password, onUsername, onPassword, onSubmit, onSecret, editable, passwordHelp, placeholders, passwordRef,
}: CredentialFieldsProps) {
  const { t } = useTranslation("auth");
  const own = useRef<TextInput>(null);
  const secret = passwordRef ?? own;
  return (
    <>
      <Field
        label={t("username")}
        value={username}
        onChange={onUsername}
        placeholder={placeholders.username}
        autoCapitalize="none"
        autoCorrect={false}
        autoComplete="username"
        textContentType="username"
        returnKeyType="next"
        submitBehavior="submit"
        editable={editable}
        onSubmitEditing={() => secret.current?.focus()}
      />
      <Field
        ref={secret}
        label={t("password")}
        value={password}
        onChange={onPassword}
        placeholder={placeholders.password}
        help={passwordHelp}
        secret={{ show: t("showPassword"), hide: t("hidePassword") }}
        autoCapitalize="none"
        autoCorrect={false}
        autoComplete="current-password"
        textContentType="password"
        returnKeyType="go"
        editable={editable}
        onFocus={() => onSecret(true)}
        onBlur={() => onSecret(false)}
        onSubmitEditing={onSubmit}
      />
    </>
  );
}
