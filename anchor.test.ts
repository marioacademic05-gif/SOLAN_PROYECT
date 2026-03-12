describe("Pruebas de Certificación", () => {
  const student = pg.wallet.keypair; // Usaremos nuestra propia wallet como estudiante para la prueba
  const skill = "PostgreSQL";

  it("¡Emite una medalla correctamente!", async () => {
    // Calculamos la dirección de la cuenta (PDA)
    const [badgePda] = anchor.web3.PublicKey.findProgramAddressSync(
      [
        Buffer.from("badge"),
        pg.wallet.publicKey.toBuffer(),
        Buffer.from(skill),
      ],
      pg.program.programId
    );

    const tx = await pg.program.methods
      .issueBadge(skill, 95)
      .accounts({
        badgeAccount: badgePda,
        authority: pg.wallet.publicKey,
        student: pg.wallet.publicKey,
        systemProgram: web3.SystemProgram.programId,
      })
      .rpc();

    console.log("Transacción exitosa:", tx);

    const badge = await pg.program.account.skillBadge.fetch(badgePda);
    console.log("Habilidad guardada:", badge.skillName);
    console.log("Nivel:", badge.level.toString());
  });
});