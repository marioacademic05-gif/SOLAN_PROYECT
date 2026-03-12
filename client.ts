// Ejemplo para leer la información de una medalla
const skill = "PostgreSQL";
const [badgePda] = anchor.web3.PublicKey.findProgramAddressSync(
  [
    Buffer.from("badge"),
    pg.wallet.publicKey.toBuffer(),
    Buffer.from(skill),
  ],
  pg.program.programId
);

try {
  const badgeAccount = await pg.program.account.skillBadge.fetch(badgePda);
  console.log(`Habilidad: ${badgeAccount.skillName}, Nivel: ${badgeAccount.level}`);
} catch (e) {
  console.log("Aún no tienes esta medalla emitida.");
}