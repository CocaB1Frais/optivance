# Journal des versions

## 1.3.0 — 2026-12-02

- **Nouveau look « Graphite »** : interface sombre premium et minimaliste, accent menthe, boutons principaux blancs.
- **Mise à jour dans l'application** : un bandeau en haut de la fenêtre annonce la nouvelle version ; « Mettre à jour » la télécharge, la vérifie et redémarre OPTIVANCE.
- **Fichiers cloud à la demande** (OneDrive, Google Drive, Dropbox…) : seule la place réellement occupée sur le disque est comptée ; la partie restée en ligne est affichée à part (☁) et n'est jamais téléchargée pendant l'analyse.
- **Taille de l'interface** : 125 % automatiquement sur les grands écrans (2K, 4K), réglable dans Paramètres › Général (100 à 150 %).
- **Carte des dossiers** : fines séparations entre les cases pour mieux les distinguer.

## 1.2.0 — 2026-11-14

- **Mise à jour intégrée** : OPTIVANCE vérifie s'il existe une nouvelle version (au plus une fois par jour, désactivable dans Paramètres › À propos) et la propose ; un clic suffit pour la télécharger, la vérifier (empreinte SHA-256) et redémarrer, sans repasser par GitHub. Paramètres et historique conservés.
- Seule connexion de l'application : une requête à GitHub pour connaître la dernière version, sans aucune donnée personnelle.

## 1.1.1 — 2026-11-14

- **Clic droit du Bureau** : l'entrée « OPTIVANCE » est ajoutée au premier lancement et annoncée par une notification ; désactivable dans Paramètres › Stockage (jamais rajoutée ensuite) ; mise à jour si l'application est déplacée.
- Nouvelles captures de la page de présentation (Stockage, Nettoyage, Optimisation, Monitoring), sans données personnelles.

## 1.1.0 — 2026-11-14

- **FPS en jeu** pour tous les jeux (DirectX, OpenGL, Vulkan — vérifié sur Spider-Man 2 et Minecraft), lus dans les événements de Windows, sans injection ; coût mesuré inférieur à 0,01 % du processeur.
- **Widget automatique** : apparaît quand un jeu plein écran ou sans bordure est au premier plan, disparaît en le quittant ; reste au-dessus du jeu ; conseil « sans bordure » en plein écran exclusif.
- **Un seul fichier** : `OPTIVANCE.exe` contient le moteur (extrait et vérifié par empreinte SHA-256 au premier lancement).
- Page de présentation GitHub ; `OPTIVANCE.exe` téléchargeable directement et présent à la racine du dépôt.

## 1.0.3 — 2026-11-14

- **Désinstallation** en un clic : `Desinstaller OPTIVANCE.cmd` dans le dossier, ou Paramètres › Désinstallation (réglages restaurés, application et données supprimées, aucun autre fichier touché).
- **Optimisation** et **Nettoyage** redessinés en cartes : onglets, recherche, filtre de risque, masquage des réglages appliqués, date d'application.
- Barre de titre intégrée : plus de bande ni de trait, icônes réduire / agrandir / fermer dessinées.

## 1.0.2 — 2026-11-14

- **Cartes AMD** : température, consommation, fréquence et activité via la bibliothèque ADL du pilote AMD (cartes dédiées et puces graphiques intégrées ; vérifié sur la puce intégrée d'un Ryzen 9600X).
- Application plus légère (67 Mo au lieu de 73 Mo) : traductions inutilisées de .NET retirées.
- `build.ps1` ne garde plus de copie en double ; option `-Clean` pour un dossier minimal.
- Numéro de version affiché dans la barre latérale.

## 1.0.1 — 2026-11-14

- Dépôt réorganisé : tout le code dans `source/`, racine réduite à l'essentiel.
- Bouton « Télécharger » en tête de la page GitHub ; archive au nom fixe `OPTIVANCE-win-x64.zip`.
- `build.ps1` place `OPTIVANCE.exe` directement à la racine du dossier.

## 1.0.0 — 2026-11-14

Première version distribuée.

- **Stockage** : analyse MFT directe (une autorisation par session), repli automatique en analyse standard, arborescence, treemap avec cadres de dossiers, types de fichiers, suppression (Corbeille ou définitive), onglet **Gros fichiers et doublons** (filtres taille / date / extension, doublons vérifiés par contenu).
- **Monitoring** : capteurs sans pilote, widget transparent (indicateurs au choix, mode réduit, déplaçable), alertes température et espace disque, raccourcis globaux.
- **Nettoyage** : standard (Corbeille) et approfondi (emplacements Windows), aperçu et confirmation.
- **Optimisation** : alimentation, réglages Windows, démarrage, services et tâches planifiées ; niveau de risque, sauvegarde et restauration.
- **Historique** et **Paramètres** locaux ; zone de notification ; barre de titre intégrée.
- Version portable : un seul `OPTIVANCE.exe` (.NET inclus) et son dossier `moteur`.
