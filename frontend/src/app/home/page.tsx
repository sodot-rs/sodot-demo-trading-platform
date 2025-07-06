import { redirect } from "next/navigation";
import { cookies } from "next/headers";
import {
  API_KEY_ID_COOKIE_KEY,
  CONNECTION_ID_COOKIE_KEY,
} from "@/lib/constants";
import WelcomeContainer from "./WelcomeContainer";

export default async function WelcomePage() {
  const cookieStore = cookies();
  const apiKeyId = (await cookieStore).get(API_KEY_ID_COOKIE_KEY)?.value;
  const connectionId = (await cookieStore).get(CONNECTION_ID_COOKIE_KEY)?.value;

  if (!apiKeyId && !connectionId) {
    redirect("/");
  }

  return <WelcomeContainer apiKeyId={apiKeyId} connectionId={connectionId} />;
}
