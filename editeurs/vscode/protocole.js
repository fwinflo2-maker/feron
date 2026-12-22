// Dialogue avec « feron serveur » : messages JSON-RPC sur l'entrée et la
// sortie standard. Sans dépendance, ni à VS Code, ni à npm.
"use strict";
const { spawn } = require("node:child_process");

class Serveur {
  /**
   * @param {string} commande
   * @param {{ avis: (methode: string, params: any) => void, fin: (raison: string) => void }} suites
   */
  constructor(commande, suites) {
    this.suites = suites;
    this.attentes = new Map();
    this.dernier = 0;
    this.recu = Buffer.alloc(0);
    this.ferme = false;
    this.processus = spawn(commande, ["serveur"], { stdio: ["pipe", "pipe", "ignore"], windowsHide: true });
    this.processus.stdout.on("data", (morceau) => this.lire(morceau));
    this.processus.stdin.on("error", () => {});
    this.processus.on("error", (e) => this.terminer(e.message));
    this.processus.on("exit", (code) => this.terminer(`le serveur s'est arrêté (code ${code})`));
  }

  terminer(raison) {
    if (this.ferme) return;
    this.ferme = true;
    for (const { refuser } of this.attentes.values()) refuser(new Error(raison));
    this.attentes.clear();
    this.suites.fin(raison);
  }

  envoyer(message) {
    if (this.ferme) return;
    const texte = Buffer.from(JSON.stringify({ jsonrpc: "2.0", ...message }), "utf8");
    this.processus.stdin.write(`Content-Length: ${texte.length}\r\n\r\n`);
    this.processus.stdin.write(texte);
  }

  prevenir(method, params) {
    this.envoyer({ method, params });
  }

  demander(method, params) {
    if (this.ferme) return Promise.reject(new Error("le serveur est arrêté"));
    const id = ++this.dernier;
    return new Promise((accepter, refuser) => {
      this.attentes.set(id, { accepter, refuser });
      this.envoyer({ id, method, params });
    });
  }

  lire(morceau) {
    this.recu = Buffer.concat([this.recu, morceau]);
    for (;;) {
      const fin = this.recu.indexOf("\r\n\r\n");
      if (fin < 0) return;
      const taille = Number(/content-length: *(\d+)/i.exec(this.recu.toString("ascii", 0, fin))?.[1]);
      if (!Number.isInteger(taille)) return this.terminer("réponse illisible du serveur");
      const debut = fin + 4;
      if (this.recu.length < debut + taille) return;
      const texte = this.recu.toString("utf8", debut, debut + taille);
      this.recu = this.recu.subarray(debut + taille);
      this.traiter(JSON.parse(texte));
    }
  }

  traiter(message) {
    if (message.method) return this.suites.avis(message.method, message.params);
    const attente = this.attentes.get(message.id);
    if (!attente) return;
    this.attentes.delete(message.id);
    if (message.error) attente.refuser(new Error(message.error.message));
    else attente.accepter(message.result);
  }

  /** Demande au serveur de finir, puis l'arrête s'il tarde. */
  async arreter() {
    if (this.ferme) return;
    const secours = setTimeout(() => this.processus.kill(), 2000);
    this.processus.once("exit", () => clearTimeout(secours));
    await this.demander("shutdown").catch(() => {});
    this.prevenir("exit");
  }
}

module.exports = { Serveur };
