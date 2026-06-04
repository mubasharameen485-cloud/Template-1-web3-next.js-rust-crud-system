"use client";
import dynamic from "next/dynamic";
import CrudMaster from "../components/CrudMaster";

const WalletMultiButtonDynamic = dynamic(
  async () => (await import("@solana/wallet-adapter-react-ui")).WalletMultiButton,
  { ssr: false }
);

export default function Home() {
  return (
    <main className="flex min-h-screen flex-col items-center p-10 bg-gray-900 text-white">
      <h1 className="text-4xl font-bold mb-8 text-blue-400">Template 1: The CRUD Master</h1>
      <WalletMultiButtonDynamic />
      <CrudMaster />
    </main>
  );
}