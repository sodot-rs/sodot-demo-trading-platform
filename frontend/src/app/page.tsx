import { cookies } from "next/headers";
import React from "react";
import { redirect } from "next/navigation";
import { API_KEY_ID_COOKIE_KEY } from "@/lib/constants";
import ImportApiKeyForm from "@/components/welcome/ImportApiKeyForm";

export default async function Welcome() {
  const cookieStore = cookies();
  const apiKeyId = (await cookieStore).get(API_KEY_ID_COOKIE_KEY)?.value;
  if (apiKeyId) {
    redirect("/home");
  }

  return (
    <div className="flex flex-col pt-32 items-center min-h-screen gap-10 bg-gray-50 font-[family-name:var(--font-geist-sans)] text-gray-900">
      <div className="text-center">
        <h1 className="text-3xl md:text-4xl font-bold mb-1">
          <span className="text-blue-600">Sodot Demo Trading Platform</span>
        </h1>
        <h2 className="text-2xl md:text-3xl font-semibold text-gray-700">
          Secure trading keys using MPC
        </h2>
      </div>
      <ImportApiKeyForm />
    </div>
  );
}
