import type { Metadata } from "next";
import { Geist, Geist_Mono } from "next/font/google";
import "./globals.css";
import Navbar from "@/components/layout/Navbar";
import { AuthProvider } from "@/components/context/AuthContext";
import { TutorialProvider } from "@/components/context/TutorialContext";
import AppTutorialOverlay from "@/components/layout/AppTutorialOverlay";
import SessionTimeoutModal from "@/components/shared/SessionTimeoutModalWrapper";

const geistSans = Geist({
  variable: "--font-geist-sans",
  subsets: ["latin"],
});

const geistMono = Geist_Mono({
  variable: "--font-geist-mono",
  subsets: ["latin"],
});

export const metadata: Metadata = {
  title: "Sodot Exchange Trading Demo",
  description: "Welcome to the Sodot Exchange API Vault Trading Demo",
  icons: {
    icon: "/mini-logo.svg",
    shortcut: "/mini-logo.svg",
  },
};

export default function RootLayout({
  children,
}: Readonly<{
  children: React.ReactNode;
}>) {
  return (
    <html lang="en">
      <body
        className={`${geistSans.variable} ${geistMono.variable} antialiased`}
      >
        <TutorialProvider>
          <AuthProvider>
            <Navbar />
            <AppTutorialOverlay />
            {children}
            <SessionTimeoutModal />
          </AuthProvider>
        </TutorialProvider>
      </body>
    </html>
  );
}
