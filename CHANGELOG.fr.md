# Historique des changements

Généré par `cargo xtask version` à partir des fichiers de `.changeset/`. La version anglaise est [CHANGELOG.md](CHANGELOG.md).

## 0.4.9 (2026-12-25)

### Corrections

- Compresser, extraire, ou copier ou déplacer depuis une archive vers un endroit où seuls les administrateurs peuvent écrire (`C:\`, Program Files) demande désormais l'autorisation avant de commencer, au lieu d'échouer.
- De nombreuses corrections et petites améliorations : une mise à jour qui demande les droits d'administrateur le dit et propose de mettre à jour en tant qu'administrateur ; les programmes et raccourcis peuvent être glissés dans les favoris ; une commande peut avoir plusieurs raccourcis clavier ; une valeur de réglage abîmée ne réinitialise plus tous les réglages ; les scripts (.py, .vbs, .js...) peuvent être déposés sur un dossier pour s'y exécuter ; l'extraction dans le dossier lui-même demande quoi faire des noms déjà pris (Garder les deux, Remplacer, Ignorer) au lieu de les ignorer en silence, et un mot de passe saisi après avoir changé de dossier extrait toujours là où il a été demandé ; les résultats de recherche peuvent être renommés sur place ; la Visionneuse de photos Windows parcourt les photos dans l'ordre de la vue ; tant qu'un menu est ouvert, le clavier agit sur le menu, pas sur la liste derrière ; épingler l'une de deux commandes de même nom ne désépingle plus l'autre ; le bouton « + » dit ce qu'il fait ; un onglet rouvert garde son historique Précédent et Suivant ; « Nouveau dossier » reste dans la barre d'outils pendant que des éléments sont sélectionnés ; dans l'Aperçu rapide, Tout sélectionner prend le texte affiché ; les lecteurs d'écran lisent les dates comme le réglage de date les montre ; l'icône d'un programme ou d'un raccourci remplit sa tuile dans la vue Photos ; la Corbeille dit combien d'éléments n'ont pas pu être lus ; un lecteur réseau que Windows connaît sans l'avoir connecté est listé comme non connecté et se connecte à l'ouverture ; et une adresse sans serveur ne reçoit aucune suggestion.
- Les dossiers affichent leur propre icône partout, la recherche d'un onglet revient avec l'onglet, et la liste peut afficher les colonnes Durée et Débit pour la musique et la vidéo. Quick Look passe au fichier suivant avec les flèches, le tactile permet de glisser des fichiers vers d'autres programmes et de sélectionner en balayant, et « Coller le raccourci » rejoint le menu du dossier. Les serveurs SFTP qui ne peuvent signer qu'avec l'ancien SHA-1 sont refusés jusqu'à ce que vous les autorisiez, un dossier sur un lecteur que Tetra ne voit pas reste dans l'Explorateur, et la Corbeille indique sur sa propre ligne quand certains éléments n'ont pas pu être lus.
- Une série de corrections venues d'Arke 0.15.0 : surveiller un dossier réseau ne risque plus d'écran bleu, un dépôt dont les enregistrements pointent vers un serveur n'y est plus suivi, les paramètres importés montrent les programmes qu'ils lanceraient avant d'en reprendre un, les fichiers virtuels collés ne sont plus tronqués en silence, et un fichier de paramètres, d'étagère, de vues de dossier, d'historique de recherche, de session ou d'étiquettes illisible est copié à côté au lieu d'être écrasé — les entrées d'une version ultérieure sont gardées telles quelles. Les étiquettes changées juste avant de quitter sont enregistrées, Maj+Suppr dans une zone de texte n'atteint plus la liste de fichiers, un point-virgule dans un chemin ne termine plus une commande Windows Terminal, Win+E rouvre l'Explorateur après la désactivation du gestionnaire de dossiers, maintenir Entrée ne répète plus l'ouverture, tout sélectionner dans un long aperçu copie vraiment tout, un zip partiel restant n'arrête plus la compression suivante, l'arborescence de la barre latérale montre ses premiers dossiers par nom, les noms d'onglets épinglés survivent à un glisser annulé, les colonnes de liste laissent la place aux marques d'état, et Ctrl+T porte le nom de ce que fait le bouton « + ».
- La conversion demande désormais les détails pour les images en PDF et les pages de PDF en images : plusieurs images peuvent devenir un seul PDF (taille de page, orientation, ajustement, marge et qualité), et les pages d'un PDF peuvent devenir des fichiers PNG, JPEG, WebP ou TIFF jusqu'à 600 dpi, avec une plage de pages et un dossier facultatif portant le nom du document.

## 0.4.8 (2026-12-24)

### Corrections

- Dans la visionneuse PDF de Tetra, la molette de la souris tourne désormais les pages (une page agrandie défile d’abord, puis tourne à son extrémité). Ctrl+molette zoome autour du pointeur, et le pincement sur le pavé tactile zoome aussi.
- Les noms longs des tuiles reviennent à la ligne lettre par lettre et remplissent les deux lignes. Un nom encore coupé s'affiche en entier quand le pointeur s'y arrête un instant.

## 0.4.7 (2026-12-24)

### Corrections

- La recherche sur tout le PC suit les changements sans reconstruction complète : chaque lecteur a son index, et les modifications s'appliquent au fil de l'eau. Dans Paramètres › Recherche, on peut rétablir une exclusion par défaut ou exclure d'un coup plusieurs dossiers très actifs.
- Les PDF peuvent désormais s’ouvrir formellement, pas seulement en aperçu : le volet d’aperçu et Quick Look affichent les boutons « Ouvrir dans Tetra » et « Ouvrir avec l’application par défaut ». La visionneuse PDF de Tetra tourne les pages, zoome, sélectionne et copie le texte et recherche avec Ctrl+F ; l’autre bouton confie le fichier à l’application associée aux PDF.
- Les vidéos se convertissent aussi depuis le menu contextuel : MP4, MOV, MKV et WebM en MP4, GIF animé ou WebP animé, à côté de l'original. Maj+clic règle la qualité et l'échelle.

## 0.4.6 (2026-12-23)

### Corrections

- La recherche correspond désormais à une syllabe coréenne encore en cours de composition, les miniatures réseau sont créées pour les fichiers de toute taille (grands documents Office inclus), les tailles de dossier comptent les dossiers de plus de 260 caractères et choisir à nouveau la colonne triée inverse l'ordre. La recherche dans les sous-dossiers, les tailles, les miniatures et la session utilisent aussi moins de mémoire et écrivent moins sur le disque
- Les dossiers continuent de s'ouvrir dans Tetra si son exe est déplacé ou renommé pendant l'exécution, et une copie non installée rend les dossiers à l'Explorateur en quittant ; renommer vers un nom déjà pris demande quoi faire, les chemins longs se déplacent et s'annulent correctement, et le journal ne contient plus vos chemins ni noms de fichiers
- De nombreuses corrections d'Arke 0.14.2 : les fenêtres se rouvrent à leur place, les fenêtres masquées répondent à nouveau, les fenêtres contextuelles s'ouvrent sur le bon écran, Entrée dans une liste de réglages ne plante plus, les miniatures par le réseau attendent les copies et n'utilisent qu'une copie des décodeurs d'images, le GPU est relâché pendant l'absence de l'utilisateur, le double-clic sur la barre de titre suit la règle du système, un dossier s'ouvre dans un seul onglet, la Corbeille suit ses dossiers, et une ligne d'état peut être lue à voix haute
- Les fichiers récents de l'accueil ont désormais de petits onglets : Récemment utilisés, Récemment modifiés et Enregistrement auto, qui liste les fichiers de récupération auto et non enregistrés d'Office (Excel, PowerPoint, Word) pour les retrouver facilement
- Un clic droit sur une image, puis Convertir, enregistre un JPEG, PNG, WebP, AVIF, JPEG XL, TIFF, BMP, GIF, ICO, QOI ou PDF à côté de l'original. Maj+clic règle la qualité et l'échelle

## 0.4.5 (2026-12-22)

### Corrections

- Quand Tetra rencontre une erreur inattendue et doit se fermer, il affiche désormais une boîte de dialogue avec la raison et l'endroit où les détails ont été journalisés, au lieu de disparaître en silence ; le message peut être copié pour un rapport de problème

## 0.4.4 (2026-12-22)

### Corrections

- Le badge Git/SVN d'un élément modifié est désormais un cercle ambre avec un crayon au lieu d'un point d'exclamation rouge, qui ressemblait à une erreur ; le rouge et le point d'exclamation restent réservés aux éléments manquants et en conflit

## 0.4.3 (2026-12-22)

### Corrections

- Les fichiers locaux portant l'attribut hors ligne ne s'affichent plus comme en ligne uniquement dans la recherche sur tout le PC (et leur aperçu refonctionne) : ce bit seul ne fait pas un espace réservé cloud, il ne compte qu'avec un point d'analyse à côté, et les résultats revérifient la marque sur le fichier tel qu'il est maintenant

## 0.4.2 (2026-12-21)

### Corrections

- Les aperçus PDF sont dessinés dans l'application. Le texte d'un PDF peut être sélectionné et copié, et Ctrl+F le recherche tant qu'un PDF est à l'écran.
- Les badges Git et SVN ne restent plus périmés : un changement fait pendant la lecture des états (ou un conflit résolu dans un autre client) pouvait laisser l'ancien badge, comme × sur un élément désormais seulement modifié ou ajouté

## 0.4.1 (2026-12-21)

### Corrections

- Définir des fichiers OneDrive sur « Toujours conserver sur cet appareil » (ou libérer de l’espace) met désormais à jour leur marque cloud dans la liste sans appuyer sur F5
- Ouvrir plusieurs fichiers de dossiers différents à la fois, comme des résultats de recherche, les transmet désormais ensemble à leur programme, afin qu’un lecteur les reçoive comme une seule liste de lecture plutôt qu’un par un (#1979)
- Les éléments « Envoyer vers », comme « Périphérique Bluetooth », « Destinataire » et les raccourcis propres aux applications, font désormais leur travail au lieu de ne rien faire (#1877)
- Supprimer, déplacer ou copier des dizaines de milliers de fichiers ne fige plus Tetra pendant des secondes à la fin (8 s pour 20 000 fichiers), et l’opération elle-même se termine plus tôt
- Un serveur WebDAV derrière un proxy inverse ne liste plus son propre dossier comme un élément en son sein, un serveur qui refuse une requête ne dit plus « un élément du même nom existe », et le journal n’affiche plus le nom d’utilisateur dans l’adresse d’un emplacement (#1991)
- Les fichiers que vous supprimez apparaissent désormais immédiatement dans un onglet Corbeille ouvert, même pendant son chargement (#1881)
- La barre de progression d’une suppression définitive avance désormais jusqu’à la fin au lieu de s’arrêter au milieu d’un gros dossier
- Les serveurs FTP qui ne demandent pas de connexion et accueillent avec « 230 Ready! » se connectent désormais au lieu d’échouer avec une erreur du serveur (#2071)
- Copier un nouveau fichier vers un serveur FTP qui répond bizarrement au sujet de noms inexistants n’échoue plus avec « un élément de ce nom est apparu entre-temps » (#2074)
- Les dossiers sur un serveur WebDAV qui répond à une adresse de dossier sans barre oblique finale par une redirection peuvent de nouveau être ouverts, déplacés et supprimés (#2094)
- Une image disque éjectée depuis un programme de lecteur virtuel ne laisse plus sa lettre de lecteur dans la barre latérale et sur Accueil (#2111)
- Lorsque Win+E ouvre l’Explorateur de fichiers parce qu’un programme exécuté en tant qu’administrateur, comme un jeu, est au premier plan, le rapport de problème le dit désormais (#1915)
- Les fichiers collés depuis un autre ordinateur via un outil de partage de clavier et de souris indiquent désormais à l’outil qu’ils ont été collés, comme le fait l’Explorateur de fichiers, et Annuler arrête un collage qui attend encore l’outil (#1705)
- Bureau, Téléchargements et les autres dossiers utilisateur que vous avez déplacés vers un autre lecteur conservent leurs noms et icônes dans la liste, la barre de chemin et les titres d’onglets (#1820)
- Les noms d'entrées d'archive contenant des sauts de ligne ou d'autres caractères de contrôle s'affichent sur une ligne dans l'aperçu au lieu de casser la mise en page
- Les fenêtres du panier de fichiers et de surveillance de dossiers s'ouvrent désormais centrées sur le moniteur où se trouve Tetra
- Les fichiers copiés dans Tetra ne font plus attendre les autres programmes sur le presse-papiers après la fermeture des fenêtres de Tetra, ce qui pouvait empêcher de copier des fichiers depuis une session Bureau à distance
- Faire glisser un rectangle de sélection avec Ctrl inverse désormais la sélection des éléments atteints, comme dans l'Explorateur, au lieu de simplement les ajouter
- Un lecteur réseau mappé non connecté est de nouveau listé quel que soit le programme qui le fournit (comme un lecteur SSHFS), comme dans l'Explorateur de fichiers, et l'ouvrir le reconnecte
- L'éjection d'un lecteur de disque indique désormais que le disque a été éjecté au lieu de « peut être retiré en toute sécurité »
- Afficher une sauvegarde des paramètres exportée ouvre désormais son dossier dans un nouvel onglet (ou fait passer l'onglet existant au premier plan) et laisse les Paramètres ouverts
- Ouvrir à nouveau un raccourci de dossier depuis l'extérieur de Tetra fait désormais passer au premier plan l'onglet qui affiche déjà sa cible au lieu d'ouvrir un nouvel onglet à chaque fois
- L'arborescence suit désormais aussi le dossier ouvert sur un lecteur réseau affiché sous Réseau, une fois le lecteur chargé
- Avec le clic simple activé, pointer l'un de plusieurs fichiers sélectionnés ne réduit plus la sélection à celui-ci, vous pouvez donc tous les faire glisser ensemble
- Appuyez sur F1 ou choisissez Aide dans le menu engrenage pour ouvrir la nouvelle aide HTML, avec sommaire et captures
- La fenêtre de candidats de la méthode de saisie s'affiche à côté du texte saisi dans chaque zone de texte, y compris celle de renommage dans la liste de fichiers, et la méthode de saisie reste activée dans une zone de texte tant qu'elle a le clavier
- La recherche sur tout l'ordinateur continue de fonctionner avec un ancien service de recherche installé : Tetra et le service conviennent désormais d'une version du protocole au lieu de se déconnecter quand elles diffèrent
- La recherche sur tout l'ordinateur ne reste plus sur « mise à jour en cours » quand un lecteur met trop longtemps à répondre pendant que la surveillance de ses changements commence
- La copie de fichiers dont le chemin dépasse 260 caractères n'échoue plus avec « chemin trop long » sur les lecteurs où Tetra n'utilise pas sa copie rapide
- « Ouvrir dans un nouvel onglet » dans un menu ouvre désormais l'onglet derrière celui au premier plan, comme Ctrl+clic, au lieu d'y basculer
- Dans les Propriétés d'un dossier, Tab atteint désormais la barre « où va l'espace » et chacun des plus grands dossiers, et un lecteur d'écran les lit
- Supprimer dans l'aperçu rapide passe désormais toujours à l'élément suivant (ou au précédent à la fin) au lieu de fermer
- Le pincement sur le pavé tactile zoome désormais les images de l'aperçu rapide en douceur au lieu de par paliers
- Dans une fenêtre étroite, les colonnes de la Corbeille n'écrasent plus la colonne Nom ; la colonne de l'emplacement d'origine reste masquée jusqu'à ce qu'il y ait de la place pour les deux
- Les coins supérieurs de la fenêtre sont plus faciles à saisir pour la redimensionner
- Les recherches enregistrées (`.search-ms`), comme celles du dossier Saved Searches de Phone Link, s'ouvrent désormais comme dans l'Explorateur de fichiers au lieu d'échouer à s'afficher dans Tetra
- Appuyer deux fois rapidement sur le bouton latéral précédent ou suivant de la souris avance maintenant d'un pas par appui au lieu de trois pas pour deux appuis
- La taille sur le disque d'un dossier correspond désormais aux Propriétés de Windows pour les fichiers compressés par Windows (Compact OS) et pour les fichiers compressés comptés depuis la table des fichiers du lecteur
- La taille sur le disque d'un dossier dans les Propriétés compte désormais les fichiers compressés comme stockés même quand la recherche sur tout l'ordinateur est activée : la première réponse apparaît aussitôt et la taille est corrigée un instant plus tard si elle diffère
- Le canal de mise à jour stable ne propose plus les préversions, même lorsque leur version n'a pas de suffixe de préversion
- Une mise à jour qui échoue en cours de route, par exemple lorsqu'un programme de sécurité emporte la nouvelle version, ne laisse plus le fichier du programme Tetra manquant, ce qui faisait répondre l'Explorateur « Classe non enregistrée » pour chaque dossier
- Win+E, les dossiers d'autres applications et le redémarrage de Tetra ne basculent plus vers une fenêtre Tetra sur un autre bureau virtuel : ils utilisent une fenêtre du bureau actuel ou en ouvrent une nouvelle
- La recherche sur cet ordinateur n'indexe plus d'elle-même les lecteurs WebDAV (comme une bibliothèque SharePoint), qui cessent donc de se déconnecter ; vous pouvez toujours en ajouter un à la recherche à la main
- La fermeture d'une fenêtre libère ses graphismes, les gestes du pavé tactile et la prise en charge du lecteur d'écran pendant que la fenêtre existe encore, dans l'ordre attendu par Windows, ce qui laissait probablement parfois Tetra sans réponse après la fermeture de sa dernière fenêtre ; si cela se reproduit, le journal indique à quelle étape
- Le zoom Ctrl+molette et par pincement passe désormais par l'affichage Liste entre Détails et les tailles d'icônes, au lieu de sauter directement aux petites icônes

## 0.4.0 (2026-12-20)

### Nouvelles fonctionnalités

- Les archives (zip, 7z, rar, tar et autres) s'ouvrent comme des dossiers : un double-clic y entre, sauf si un autre programme est celui par défaut pour le type, et « Ouvrir comme un dossier » dans le menu le fait toujours (#515)
- `tetra.exe pack.zip` et un type qui s'ouvre avec Tetra entrent dans l'archive, et avec « Ouvrir les dossiers dans Tetra » activé, une archive qu'un autre programme ouvre comme un dossier aussi (#1063)
- Dans un zip, l'affichage Détails montre aussi la taille compressée et le ratio de chaque fichier, et dans toute archive un cadenas marque ce qui demande le mot de passe (#515)
- Dans une archive, Propriétés montre sa taille compressée, sa méthode et sa somme de contrôle, et « Extraire » dans la barre d'outils et le menu extrait tout à côté de l'archive (#515)
- Un zip peut être modifié comme un dossier : y coller, y déposer des fichiers ou les déposer directement sur son icône, en sortir des éléments, renommer, supprimer et créer de nouveaux dossiers, avec Ctrl+Z pour annuler. L'ancien zip n'est remplacé qu'une fois le nouveau terminé (#515) (#1490)
- Ajoutez un serveur FTP comme emplacement réseau : parcourez-le, copiez des fichiers, créez des dossiers, renommez et supprimez, avec des noms en UTF-8 ou GBK ; Tetra demande avant d'envoyer le mot de passe et les fichiers sans chiffrement (#1169)
- Les fichiers extraits d'une archive téléchargée gardent la marque de téléchargement, comme dans l'Explorateur de fichiers, donc Windows demande toujours avant de lancer un programme qui en vient
- Les fichiers et dossiers peuvent désormais être copiés et déplacés vers les téléphones, liseuses et autres appareils connectés en USB, par collage ou glisser-déposer, comme dans l'Explorateur (#737, #913)
- Sur un téléphone ou un autre appareil, les fichiers et dossiers peuvent être supprimés (définitivement, après confirmation), renommés et déplacés entre ses dossiers, et de nouveaux dossiers peuvent être créés, dans la mesure où l'appareil le permet (#737, #607)
- Un appareil sur lequel on ne peut pas écrire, comme un iPhone, un appareil photo ou une carte mémoire verrouillée, n'accepte plus un dépôt pour échouer ensuite : les menus ne proposent pas ce qu'il ne peut pas faire, et un dépôt dessus le dit aussitôt (#737)
- Une copie vers un appareil sans assez d'espace libre est refusée avant de commencer, un fichier déplacé ne quitte sa place qu'une fois sa copie complète, et un fichier coupé en cours de route (annulé, câble retiré, écran verrouillé) est supprimé de l'appareil, ou nommé quand ce n'est pas possible (#737)

### Corrections

- Une archive ouverte comme un dossier a la même icône dans son onglet, les favoris, l'Accueil et la barre de chemin que dans la liste des fichiers
- Un fichier d'une archive demandé par deux choses au même moment n'est sorti qu'une fois, pas deux
- Une copie entre les dossiers d'un téléphone apparaît aussitôt, et un déplacement qu'un téléphone refuse le dit au lieu de sembler fait
- Supprimer un dossier ou un fichier créé avec Tetra sur un téléphone ne laisse plus le téléphone sans réponse pendant des minutes
- Une adresse FTP saisie dans la barre d'adresse avec son mot de passe, comme `ftp://user:password@host`, se connecte avec, comme l'Explorateur de fichiers ; le mot de passe ne sert que pour cette session et n'apparaît jamais dans le chemin, les onglets ou l'historique (#1169)
- Déposer des fichiers sur un dossier ou un zip de la barre de favoris les met dedans ; seul un dépôt sur ses bords ajoute un dossier aux favoris à côté

## 0.3.0 (2026-12-19)

### Nouvelles fonctionnalités

- Un dossier dans un dossier groupé n'est plus groupé pour autant : le regroupement appartient désormais au dossier où il a été défini, tandis que l'affichage et le tri continuent d'être hérités (#478)

### Corrections

- La recherche d'un texte commençant par des chiffres, comme `1080p`, trouve aussi les noms avec une majuscule ensuite, comme `1080P` (#1364)
- Une vidéo filmée à la verticale affiche désormais dans l’aperçu la taille visible (1080 × 1920), et non la taille horizontale sous laquelle elle est enregistrée
- Les boutons Réduire, Agrandir et Fermer de Windows ne transparaissent plus sur ceux de Tetra quand un outil étend le cadre dans la fenêtre
- Avec « Développer jusqu’au dossier ouvert », l’arborescence sous Ce PC s’ouvre jusqu’au dossier actuel même s’il est un favori, et le favori reste la ligne marquée (#1486)
- Les gros dossiers s'ouvrent plus vite : leurs fichiers sont lus par plus grands blocs et listés pendant que la fenêtre se crée encore, si bien qu'un dossier ouvert depuis un autre programme, ou en démarrant Tetra avec lui, affiche ses fichiers plus tôt
- Les premiers menus contextuels après une mise à jour, un redémarrage ou la fermeture de Tetra ne mettent plus plus de temps à afficher les éléments des autres programmes : ce qui a été appris est conservé (#726)
- Les fenêtres de la dernière session qui reviennent derrière une autre sont remplies par leur contenu, sans bande vide à droite ni en bas (#1756)
- Après une mise à jour ou un redémarrage, les fenêtres de la dernière session reviennent dans leur ordre sur la barre des tâches et empilées comme avant, la dernière utilisée devant (#1730)
- Accueil, ouvert d'un côté d'un onglet divisé, n'occupe que ce côté, et le dossier de l'autre côté reste visible (#1031)
- Fermer une division créée en glissant un onglet sur un autre rend les deux onglets, chacun avec son épinglage et son nom ; une division créée avec le bouton ne conserve toujours que le côté utilisé (#1300)
- Les onglets affichent l’icône personnalisée d’un dossier, comme les favoris de la barre latérale (#1176)
- Un dossier épinglé à l'Accès rapide depuis « Plus d'options » s'affiche aussitôt dans la barre latérale, sans réactiver la fenêtre (#1735)
- Un lecteur que Windows ne peut pas lire, comme une clé endommagée ou non formatée, est listé avec les autres lecteurs, et son ouverture indique la raison, avec Réessayer et Formater (#1516)
- Une mise à jour ne ramène plus un raccourci du Bureau ou du menu Démarrer que vous aviez supprimé ou déplacé (#1712)
- Dans la zone de renommage sous une icône, qui replie les noms longs sur plusieurs lignes, Maj+Haut et Maj+Bas sélectionnent ligne par ligne, et Début et Fin vont au début et à la fin de la ligne (#1593)
- Les fichiers glissés depuis la liste distante d'un programme FTP ou SFTP sont téléchargés dans le dossier où vous les déposez, au lieu que le programme dise ne pas savoir où ils ont été déposés (#699, #1373, #1615)
- Quand les onglets latéraux défilent, l’espace vide sous eux ne prend plus de place au dernier onglet (#1631)
- Le rapport de problème masque aussi les noms d'un deuxième chemin sur la même ligne de journal (#1646)
- Correction d'un téléphone qui pouvait rester absent de Ce PC après avoir été débranché puis rebranché (#1713)
- Une archive s'ouvre désormais selon ce que dit son contenu : un tar compressé nommé `.tar` ou un zip avec la mauvaise extension n'échoue plus comme endommagé
- Quand deux copies tournent en même temps et que la seconde finit la première, sa carte de progression ne reste plus dans le coin avec « terminé » et Annuler ; elle revient à la copie encore en cours
- Une pièce jointe ou un autre fichier glissé depuis une page web dans le navigateur est enregistré comme ce fichier plutôt que comme un lien, et s'affiche comme une copie annulable pendant le téléchargement
- Une commande épinglée d’un autre programme qui ne s’applique pas à cet élément reste à sa place dans le menu contextuel, grisée, au lieu de disparaître et de déplacer les lignes en dessous (#1431)
- Dans la rangée d’icônes du menu contextuel, les libellés sous les icônes gardent leurs distances des bords et se terminent par « … » au lieu de les toucher dans les langues aux mots longs
- En compressant des fichiers de même nom et d’extensions différentes, comme `trip.docx` et `trip.pdf`, le zip porte leur nom plutôt que celui de leur dossier
- Copier un fichier de 256 Mo ou plus vers un lecteur redirigé via Bureau à distance fonctionne au lieu d'échouer avec « Le paramètre est incorrect » (#1804)
- Ouvrir \\tsclient dans une session Bureau à distance liste les lecteurs redirigés depuis votre propre ordinateur au lieu d'échouer avec « L'adresse réseau n'est pas valide » (#1804)
- Un lecteur démonté par un autre programme, comme un stockage cloud monté en disque ou une image disque éjectée, quitte Accueil, la barre latérale et ses onglets ouverts au lieu de rester jusqu'au redémarrage de Tetra (#1782)
- Maintenir la barre d'espace n'ouvre et ne ferme plus Aperçu rapide en boucle : seul l'appui lui-même le fait (#1801)
- Dans une vue divisée, Ctrl+molette et le pincement sur la partie d'Aperçu rapide qui dépasse sur l'autre côté zooment désormais l'aperçu, pas la liste de fichiers de l'autre côté derrière (#1802)
- Les infobulles et indications qui nomment une touche (Retour, Suivant, Haut, Actualiser, recherche, champ de chemin, boutons d’affichage, indication des éléments masqués de la barre d’état, etc.) montrent la touche donnée à la commande et l’omettent si vous l’avez effacée (#1778)
- Sur un Windows sans son composant PDF, l’aperçu PDF le dit au lieu d’affirmer que le fichier est peut-être protégé ou endommagé, et les miniatures PDF cessent de le demander (#1729)
- Un dossier Windows que votre compte ne peut pas ouvrir ne dit plus que l’Explorateur de fichiers ne peut pas l’ouvrir non plus (#1718)
- Les fichiers déposés sur un raccourci vers un dossier se déplacent ou se copient désormais dans ce dossier, comme dans l'Explorateur, au lieu de seulement l'ouvrir (#1786)
- La lettre de lecteur dans « Ajouter un emplacement réseau » se choisit dans une liste déroulante plutôt que dans deux rangées de boutons
- La flèche de raccourci a le même aspect sur chaque élément : sur la miniature d’une image et sur les liens symboliques, c’est désormais aussi la flèche bleue de Windows, comme sur les raccourcis voisins
- Un onglet sur un lecteur ou un partage réseau affiche l’icône du lecteur plutôt qu’un dossier, et de même les emplacements récents de la barre de chemin et les menus Retour et Suivant
- Le volet d’aperçu affiche à côté du nom d’un raccourci sa propre icône, pas un globe
- Sous Windows 10, choisir une application pour ouvrir un fichier propose « Toujours utiliser cette application » (#1004), et « Modifier… » dans Propriétés liste les applications au lieu de renvoyer aux Paramètres (#1019)
- Avec « Ouvrir les dossiers dans Tetra » activé, « Ouvrir dans une nouvelle fenêtre » de l'Explorateur ouvre aussitôt une nouvelle fenêtre Tetra, sans fenêtre de l'Explorateur d'abord (#1528)
- Dans une fenêtre étroite, les noms et descriptions des Paramètres restent lisibles au lieu de se briser à chaque lettre ; la liste ou le bouton à côté raccourcit (#1825)
- Groupés par nom, les dossiers vont désormais avec les fichiers dans les groupes de leurs lettres ; activez « Dossiers en groupe séparé » pour les garder à part. Ce choix est grisé là où il ne change rien (#1814)
- Un dossier ouvert depuis le menu Démarrer passe au premier plan ; Démarrer ne reste plus ouvert par-dessus Tetra (#1824)
- Un lien symbolique vers un fichier affiche l’icône ou la miniature de sa cible, avec la flèche de raccourci, au lieu d’une page blanche (#1854)
- Sous Windows 11, « Modifier… » dans Propriétés liste de nouveau les applications au lieu de seulement renvoyer aux Paramètres (#1865)
- L’infobulle et la surbrillance d’un bouton ne restent plus quand le pointeur saute directement hors de la fenêtre
- Un téléphone porte son propre nom dans l'onglet et la barre de chemin, et celui qui ne répond pas dit quoi faire
- Quand un dossier ouvert depuis Accueil ne peut pas s'ouvrir, Accueil reste au lieu de laisser la place à un autre dossier
- Les fichiers copiés depuis un téléphone ou un serveur se collent de nouveau, au lieu d'échouer avec « Aucune interface de ce type n'est prise en charge »
- Un dossier de téléphone avec des centaines d'éléments s'ouvre beaucoup plus vite
- Coller des milliers de fichiers coupés dans Tetra n'échoue plus avec « le presse-papiers est utilisé par un autre programme », et les autres programmes n'attendent plus le presse-papiers après une telle copie ou coupe
- Passer un dossier en Photos ou Icônes utilise la taille par défaut de Paramètres › Navigation, sauf si le dossier a sa propre taille (#1737)
- Dans un onglet divisé, Accueil dans la barre latérale s'ouvre du côté où vous êtes, même si l'autre côté affiche déjà Accueil (#1031)
- Supprimer ou déplacer un gros dossier est plus rapide : sa taille n'est plus recalculée sans cesse pendant qu'il se vide
- Sous Windows 10, l'extraction ou la liste d'un tar compressé ou d'un RAR pouvait omettre des fichiers sans le signaler quand le PC était occupé
- Y confirme à nouveau une suppression définitive, une nouvelle taille d'icône par défaut atteint les dossiers d'images, « Nouveau document texte » affiche sa touche, et les textes qui nomment une touche affichent celle donnée à la commande. Un raccourci affichant la miniature de sa cible porte à nouveau la flèche de raccourci.
- Tetra ne plante plus quand un programme qui lit l'écran interroge une fenêtre qui vient de se fermer, par exemple après une extraction
- Quand une boîte de dialogue est ouverte sur un volet (noms déjà utilisés, confirmation), les touches du volet comme Ctrl+L, F5 ou Ctrl+V n'atteignent plus le volet derrière
- Quand certains éléments à supprimer ne tiennent pas dans la Corbeille, Tetra demande maintenant avant de rien déplacer ; Annuler les laisse tous en place
- Quand un fichier ne peut pas être lu dans un zip, le message le nomme désormais au lieu de seulement compter les ignorés

## 0.2.8 (2026-12-18)

### Corrections

- L'ajout d'un favori avec Ctrl+D n'ajoute plus Bureau, Téléchargements, Documents, Images, Musique et Vidéos à la barre des favoris

## 0.2.7 (2026-12-17)

### Corrections

- Ctrl+D ajoute désormais la sélection (ou le dossier affiché) aux favoris, comme dans Chrome, au lieu de supprimer ; Suppr déplace toujours vers la corbeille

## 0.2.6 (2026-12-17)

### Corrections

- Dans le menu de l'engrenage, Thème, Couleur d'accentuation, Position des onglets et Position de la barre des favoris s'ouvrent désormais en sous-menus au survol, au lieu de remplacer le menu au clic
- Avec la barre de favoris à droite, le badge de mise à jour ne pousse plus le champ de recherche des paramètres au-delà de la fin de la ligne de titre, où son extrémité était coupée

## 0.2.5 (2026-12-17)

### Corrections

- Les boutons de division (ouvrir un volet à droite / en dessous) ont quitté la barre d'outils et sont désormais fixes à droite du champ de recherche ; ils n'apparaissent plus dans l'éditeur de la barre
- Les badges Git et SVN s'affichent désormais sur chaque élément : les noms contenant des caractères non ASCII (comme le japonais) et les éléments SVN non versionnés n'avaient pas le leur, et les grands dépôts perdaient leurs badges sans modification

## 0.2.4 (2026-12-17)

### Corrections

- La recherche d'onglets (Ctrl+Maj+A) liste désormais tous les onglets ouverts et récemment fermés ; la liste défile au lieu de s'arrêter à dix

## 0.2.3 (2026-12-17)

### Corrections

- L'ancien programme laissé à côté de Tetra après une mise à jour (`tetra.exe.old`) est désormais supprimé dès que plus rien ne s'exécute depuis lui, au lieu de rester jusqu'au prochain redémarrage
- Le bouton « Grouper par » de la barre d'outils a disparu ; le regroupement se règle dans les options de tri, selon le même critère que le tri
- Les onglets en haut sont désormais dimensionnés selon leur nom et leurs boutons, entre une largeur minimale et une largeur maximale

## 0.2.2 (2026-12-17)

### Nouvelles fonctionnalités

- Ctrl+Shift+A recherche les onglets ouverts et récemment fermés : tapez pour filtrer, Entrée bascule vers un onglet ouvert ou rouvre un onglet fermé. Mettre dans le panier n'a plus de raccourci par défaut. Un bouton de recherche d'onglets se trouve devant les onglets dans les deux dispositions
- L'état des copies de travail Git et SVN s'affiche désormais en badge après le nom, comme OneDrive : coche verte sans modification, marque rouge modifié, plus bleu ajouté, point d'interrogation gris non suivi. Un dossier affiche le pire état qu'il contient. Il est lu par la commande git/svn elle-même, en arrière-plan et uniquement pour les dossiers locaux

### Corrections

- La police de l'interface est de nouveau Pretendard JP, fournie avec l'application : une police enregistrée sous ce nom ne bascule plus vers la police système sur un ordinateur sans le fichier de police, et les paramètres affichent la valeur par défaut comme « Par défaut (Pretendard JP) »
- La rangée intégrée de la barre est désormais Nouveau dossier, Nouveau fichier, Copier, Coller, Couper, Renommer, Supprimer, Copier le chemin, Ouvrir le terminal, Trier, Affichage, Arborescence, Aperçu et les boutons de fractionnement. La palette de l'éditeur propose aussi Ouvrir le panier, Surveillance de dossier et Regrouper ; Nouveau fichier texte quitte la barre. Un onglet vertical verrouillé garde la même taille, et l'ajout ou le retrait de l'Accès rapide est relu après l'application par Windows
- La marque Tetra en haut à gauche de la fenêtre est un peu plus petite et porte maintenant le nom Tetra à côté, et la colonne verticale des onglets n'a plus de bouton qui la réduit aux icônes. Un repli enregistré est ignoré : la colonne reste ouverte avec les noms

## 0.2.1 (2026-12-16)

### Corrections

- Les correctifs d'Arke v0.13.1 et v0.13.2 sont intégrés : de nombreuses corrections de perte de données, de plantages et de menus, plusieurs dossiers s'ouvrent en onglets ou en fenêtres depuis leur menu, et les lecteurs d'écran lisent les lignes plus complètement. Avec la barre de favoris à droite, le badge de mise à jour se place à gauche du champ de recherche au lieu de pousser les boutons de la fenêtre
- L'accueil affiche désormais aussi les sections Accès rapide et Ce PC, comme la barre de favoris
- Un onglet verrouillé reste désormais simplement ouvert : il ne conserve plus son dossier, donc monter au dossier parent, précédent et suivant et toute autre navigation se font sur place au lieu d'ouvrir un nouvel onglet
- Les dossiers épinglés à l'Accès rapide de l'Explorateur ne sont plus copiés dans vos favoris, où ils apparaissaient en double à côté de la section Accès rapide ; les copies déjà présentes sont retirées, les groupes et les favoris que vous avez ajoutés vous-même restent

## 0.2.0 (2026-12-15)

### Nouvelles fonctionnalités

- Tetra intègre désormais Arke 0.13.0 : les types de fichiers courants ont leurs propres icônes, une vue Liste (Ctrl+Maj+5) fait tenir des centaines de fichiers sur quelques écrans, chaque dossier mémorise son affichage, son tri, son regroupement et ses colonnes, les copies réseau sont bien plus rapides et toute copie peut être mise en pause, un lecteur BitLocker verrouillé propose Déverrouiller, un dossier sans autorisation propose « Obtenir l’accès définitivement… », les redirections WebDAV vers un autre serveur demandent d’abord et n’envoient jamais vos identifiants, et l’interface existe aussi en thaï. Les fonctionnalités propres à Tetra (quatre volets, emplacements de la barre des favoris, ligne de titre pleine largeur, éditeur de barre d’outils, panier de fichiers, renommage par lot, étiquettes) restent inchangées.
- La barre des favoris comporte un groupe Réseau pour les lecteurs mappés, les partages et les emplacements distants enregistrés. Ce PC liste le dossier utilisateur, le stockage cloud, les lecteurs locaux, WSL, les téléphones et la Corbeille. Le menu d’un groupe peut doubler de hauteur.
- Ctrl+Alt+G, lorsqu’une boîte de dialogue Ouvrir ou Enregistrer d’une autre application est au premier plan, liste les dossiers ouverts dans Tetra. Sélectionnez-en un pour que cette boîte de dialogue l’ouvre. Le raccourci n’est enregistré qu’à ce moment-là et reste donc disponible partout ailleurs. Désactivez cette fonction dans Paramètres › Général, ou modifiez la touche dans Raccourcis clavier.
- Un programme, un raccourci ou un fichier d’icône affiche sa propre icône Windows dans la barre des favoris et dans Gérer les favoris.
- Survoler un dossier ou un fichier favori affiche désormais son chemin absolu dans une infobulle en dessous, et un clic droit sur une ligne du gestionnaire de favoris ouvre le même menu que son bouton ….
- La barre des favoris distingue les groupes, les dossiers et les fichiers : les groupes affichent une icône de pile de cartes accompagnée de la flèche de menu déroulant, les dossiers la même icône de dossier jaune que dans la liste des fichiers, et les fichiers la même icône que dans cette liste ; le menu déroulant des groupes utilise les mêmes icônes.
- Nouveau groupe et Renommer, dans la barre des favoris, ouvrent désormais Gérer les favoris avec le nom prêt à être saisi, au lieu du champ de saisie défectueux de la barre. Ce qui s’appelait « Signets » s’appelle désormais « Favoris » partout, comme dans l’Explorateur Windows ; la barre des favoris conserve son emplacement et ses groupes enregistrés.
- Un bouton en forme d’étoile au début de la barre des favoris ouvre Gérer les favoris.
- Les favoris forment désormais une seule liste : ajouter un dossier depuis un onglet, le panneau des dossiers, les Propriétés ou la fenêtre des favoris le place au même endroit, et vos favoris d'Accueil existants sont fusionnés sans doublons. L'Accueil affiche les favoris en sections — d'abord ceux sans groupe, puis chaque groupe sous son nom — et un groupe fermé dans la barre des favoris est aussi fermé dans l'Accueil.
- Une colonne d’arborescence des dossiers peut être affichée à côté des volets (Ctrl+Shift+E, ou Paramètres › Barre latérale et Accueil). Comme le volet de navigation de l’Explorateur de fichiers, elle suit le dossier du volet actif, développe les dossiers jusqu’à lui et ouvre un dossier dans le volet actif lorsque vous cliquez dessus. Faites glisser son bord pour la redimensionner, ou double-cliquez sur le bord pour rétablir la largeur par défaut.
- Ctrl+Alt+N crée un fichier texte dans le dossier que vous consultez et lance son renommage, avec le nom sélectionné et l’extension laissée telle quelle. La même commande figure dans le menu Nouveau du dossier et dans Raccourcis clavier, où les touches peuvent être modifiées.
- Le redémarrage rouvre la dernière session : onglets, disposition des volets, onglet et volet sélectionnés, couleur et verrouillage des onglets, et affichage de chaque volet. Un dossier disparu est remplacé par le dossier parent le plus proche, ou par Accueil. Un ancien fichier de paramètres encore réglé sur l’accueil, l’ancienne valeur par défaut, est basculé une fois vers la dernière session. Une seule fenêtre est utilisée par défaut : Ctrl+N, Ouvrir dans une nouvelle fenêtre et les dossiers provenant d’autres applications s’ouvrent dans des onglets, et plusieurs fenêtres enregistrées sont restaurées en une seule. Activez Autoriser plusieurs fenêtres dans Paramètres pour obtenir une fenêtre par élément.
- Au premier lancement, cinq étiquettes par défaut sont créées (Important, Travail, Personnel, Terminé, Archives), y compris dans un profil existant sans étiquette ; les supprimer ne les fait pas revenir. La zone de recherche trouve les fichiers étiquetés avec `tag:name`, et le clic droit sur le logo Tetra dans la ligne de titre n'affiche plus de menu vide.
- Une balise peut être supprimée depuis le menu des balises, ce qui la retire de tous les fichiers. La zone de recherche accepte `tag:name`, et la colonne Balises peut être triée.
- Dans le panneau de recherche, les étiquettes se choisissent comme des pastilles pour trouver les fichiers qui les ont toutes (comme taper `tag:name`). Dans Réglages › Général › Données des paramètres, les étiquettes peuvent être réinitialisées aux cinq par défaut : un fichier garde une étiquette par défaut qu'il a déjà et toutes les autres sont supprimées.
- L’éditeur de la barre affiche désormais la rangée comme la barre de titre — des icônes en une ligne — au-dessus d’une grille des boutons qui peuvent la rejoindre. Faites glisser une icône sur la barre pour l’ajouter, le long de la barre pour la déplacer (un repère montre l’espace où elle tombera), et hors de la barre pour la retirer ; il n’y a ni bouton × ni bouton +. Les changements s’appliquent avec Terminé, et Échap les abandonne. « Ensemble par défaut » demande d’abord confirmation.
- Les nouveautés, le programme d’installation et la description du service de recherche sont désormais disponibles dans les dix langues de l’interface utilisateur : les notes de publication sont traduites en japonais et en coréen (les autres langues conservent les éléments en anglais sous leurs propres titres jusqu’à leur traduction), le programme d’installation propose le japonais, le coréen, l’allemand, l’espagnol, le français, le portugais brésilien et le russe, et la description du service Tetra Index est rédigée dans la langue qu’utilisait Tetra lors de l’installation du service

### Corrections

- L’en-tête des onglets verticaux affiche le logo Tetra à la place du texte « Onglets », et les boutons Espaces de travail et Onglets en haut ont été déplacés vers les menus et le bandeau supérieur. Un nouveau bouton bascule dans l’en-tête permet de réduire la colonne d’onglets verticaux à une bande étroite d’icônes d’onglets (avec l’onglet actif, les onglets épinglés et les info-bulles), puis de la rétablir ; le choix est mémorisé. La colonne d’onglets conserve également la largeur que vous lui avez donnée en la faisant glisser.
- Le titre de la fenêtre se termine désormais par "- Tetra". Le bouton Nouveau fichier de la barre de titre utilise une icône de fichier vide au lieu d’un signe plus. La colonne Type est masquée par défaut et les extensions de noms de fichiers sont affichées par défaut ; les fichiers de paramètres existants reçoivent ces nouvelles valeurs par défaut une seule fois, puis conservent vos choix. L’onglet vertical sélectionné ne comporte plus de barre colorée à sa gauche et la barre des favoris ne comporte pas de bordure inférieure.
- Les aperçus PDF ne risquent plus de faire planter Tetra à la fermeture
- Le survol de la barre d’adresse affiche le chemin complet juste en dessous. Le nombre de volets d’un onglet fractionné s’affiche dans une pastille grise discrète, et un onglet coloré devient plus foncé avec du texte blanc lorsqu’il est sélectionné. Les nouvelles balises permettent de choisir une couleur dans une rangée d’échantillons et affichent un aperçu de la pastille obtenue. Les dates utilisent le format yyyy/MM/dd HH:mm par défaut. La touche Espace ouvre Quick Look, et Personnaliser la barre d’outils se trouve dans le menu de la barre de titre.
- Les nouveautés sont désormais rédigées dans les dix langues : les journaux des modifications en allemand, espagnol, français, portugais brésilien et russe sont entièrement traduits au lieu de revenir à l’anglais, et chaque future modification doit être traduite dans les neuf autres langues avant publication. La date de prise de vue d’une photo dans l’aperçu et les Propriétés suit l’ordre de date de la langue de l’interface, et les pourcentages (zoom, échelle de l’interface, opacité de l’arrière-plan) s’écrivent avec un espace avant le %
- Tetra intègre désormais Arke 0.12.3 : les mots de passe enregistrés sont limités à chaque emplacement (schéma, utilisateur, hôte et port) et les mots de passe existants associés uniquement à l’hôte sont repris, les redirections WebDAV ne divulguent plus les informations d’identification, l’extraction des archives s’arrête avant que le lecteur ne soit plein, les mises à jour revérifient leur signature avant installation, une instance de Tetra exécutée en tant qu’administrateur sur un bureau standard affiche un bouclier dans la ligne de titre, et le programme d’installation relance Tetra via le shell du bureau. Les fonctionnalités propres à Tetra (quatre volets, barre des favoris, éditeur de barre d’outils, panier de fichiers, renommage par lot) restent inchangées.
- Corrections du renommage par lots : l'interrupteur « Ajouter des numéros » fonctionne de nouveau avec le motif par défaut `{name}`. Les noms qui portent déjà le bon numéro restent tels quels au lieu d'être renumérotés. `{name}.{ext}` n'ajoute plus de point final aux dossiers ni aux fichiers sans extension, et un fichier inchangé n'est plus marqué comme doublon quand un autre veut prendre son nom.
- La fenêtre de renommage par lot est repensée autour de cartes par étapes (motif de nom avec jetons cliquables et préréglages, chercher et remplacer, numérotation, options) et d'un tableau d'aperçu qui surligne ce qui change et affiche le statut de chaque ligne en badge ; « Appliquer les lignes sans problème » n'apparaît que s'il y a un problème.
- Dans Gérer les favoris, un clic sur un espace vide ferme désormais le menu contextuel de la ligne, comme dans les autres menus. Les menus de débordement et de couleur d'onglet de la barre de titre se ferment de la même manière.
- La barre des favoris peut désormais être placée, en plus du haut, dans une colonne arborescente verticale à gauche (à côté des onglets verticaux) ou à droite (au bord de la fenêtre). Choisissez sa position dans Paramètres › Barre latérale et accueil ; la colonne est redimensionnable et les groupes développés ou réduits sont mémorisés.
- La barre de titre s'étend désormais sur toute la largeur de la fenêtre, au-dessus des colonnes latérales : avec l'arborescence des favoris à gauche, le logo Tetra se trouve au-dessus ; à droite, ce sont l'engrenage des paramètres et les boutons de fenêtre. Les onglets verticaux commencent juste sous la barre de titre, alignés sur le haut du contenu à côté.
- La colonne arborescente des favoris à droite n'affiche plus de trait sur son bord côté volets. Le bord prend la couleur de fond de la colonne au repos et ne s'éclaire que sous le pointeur ou pendant le glisser de redimensionnement. À gauche, le fin trait clair reste.
- La colonne de l'arborescence des favoris ne peut plus être réduite en dessous de 148px, la largeur exacte de l'engrenage des paramètres et des boutons de fenêtre au-dessus d'une arborescence à droite.
- La colonne arborescente des favoris à gauche ou à droite est désormais plus étroite par défaut (180 px au lieu de 220). Une largeur ajustée à la main est conservée.
- Dans le thème clair, l'arrière-plan du panneau de dossiers est désormais d'un blanc plus lumineux avec le matériau Mica, à peu près aussi lumineux qu'avec le matériau Uni, au lieu de la teinte plus grise qui transparaissait.
- Alt+Z n’exécute plus les programmes du Presse-papiers : un programme, un script ou un raccourci copié ouvre le dossier qui le contient en sélectionnant le fichier au lieu de l’exécuter. L’API d’intégration n’exécute désormais que les commandes de navigation et d’affichage figurant sur une liste d’autorisation ; les terminaux (y compris le terminal administrateur), l’ouverture de la sélection, les commandes du Presse-papiers, le renommage et la fermeture d’onglets ou de volets sont refusés.
- Dans le thème sombre, un onglet coloré non sélectionné affiche désormais sa couleur plus clairement, et l'onglet actuel sans couleur se repère plus facilement, avec un contour plus lumineux et un fond légèrement plus clair.
- Les versions de débogage peuvent ouvrir l'éditeur de barre d'outils au démarrage avec `ARKE_DEBUG_OPEN=toolbar-editor`, pour les captures et les vérifications manuelles sans passer par l'interface. Les versions publiées ignorent cette variable.
- La Corbeille du menu Ce PC de la barre des favoris propose désormais « Vider la Corbeille » dans son menu contextuel, avec confirmation comme la page Corbeille.
- Le nettoyage Excel n’écrase plus un classeur modifié sur le disque pendant son nettoyage, n’écrase jamais une sauvegarde existante (des sauvegardes numérotées sont utilisées à la place) et ne recrée pas un dossier supprimé. Le saut vers une boîte de dialogue vérifie désormais que la boîte de dialogue de fichier est toujours au premier plan et que sa zone de nom de fichier est active avant de saisir le chemin, puis avant d’appuyer sur Entrée, afin qu’un chemin ne puisse pas être saisi dans un autre programme.
- Les confirmations de suppression définitive commencent désormais sur Annuler : un Entrée ou Espace accidentel après Maj+Suppr ne supprime rien ; pour supprimer, il faut aller sur le bouton ou appuyer sur Y. Le basculement par Espace du programme d’aperçu externe est maintenant partagé par tous les volets et onglets au lieu de se désynchroniser, dans un classeur c’est la feuille choisie en dernier qui s’affiche même si une précédente finit de charger après, et l’aperçu d’un dossier contenant énormément d’éléments ne les rassemble ni ne les trie plus tous.
- Ctrl+Alt+D ouvre désormais une petite fenêtre contextuelle de favori, comme l’étoile des signets de Chrome : nommez le favori, choisissez le groupe de destination (ou le niveau supérieur), ou créez un groupe sur place. Si le dossier ou le fichier est déjà un favori, la fenêtre contextuelle affiche son groupe et permet de le déplacer ou de le supprimer. Ctrl+D sert toujours à supprimer, et Ctrl+Shift+D sert toujours à comparer les dossiers.
- La zone de recherche de la ligne de titre ne fait plus que la moitié de son ancienne largeur au repos, mais s’ouvre toujours à la même taille. Ajouter aux favoris place le fichier ou le dossier dans la barre des favoris. Le menu de cette barre n’affiche que les commandes qui peuvent s’exécuter, et le premier nouveau groupe ne copie plus Accès rapide dans un groupe de favoris précédents.
- La page Bien démarrer du premier lancement n’ajoute plus par défaut les éléments épinglés à Accès rapide de Windows aux favoris : ils restent listés, décochés, et le groupe Accès rapide intégré de la barre des favoris les affiche. Les anciens favoris sont copiés dans la barre des favoris sous la forme d’un seul groupe « Favoris précédents », au lieu de liens isolés.
- Un nouveau profil démarre avec des onglets verticaux et la barre de favoris en haut, quel que soit le préréglage choisi sur la page de bienvenue. Cette page demande maintenant directement, sur son premier écran, si Tetra doit ouvrir les dossiers à la place de l'Explorateur de fichiers ; rien n'est enregistré avant de le choisir là.
- Ce PC et Réseau, dans la barre des favoris, ne peuvent pas être modifiés. Ils répertorient l’ordinateur, et tout nouveau lecteur, dossier cloud, téléphone ou partage apparaît automatiquement.
- L’arborescence affiche désormais les dossiers d’un serveur de fichiers : les lecteurs réseau, les partages récemment ouverts et les emplacements distants enregistrés sont des racines dans la colonne de l’arborescence, qui s’ouvre jusqu’au dossier actuel comme sur un disque local. L’arborescence de la barre latérale suit aussi les dossiers réseau sous Réseau.
- L'éditeur de barre d'outils propose désormais le bouton « Afficher l'arborescence des dossiers » : ajouté à la barre de titre, il affiche ou masque la colonne de l'arborescence, le même interrupteur que Ctrl+Maj+E, allumé tant qu'elle est visible.
- Le menu de l’engrenage des paramètres comporte désormais un bouton bascule « Afficher l’arborescence des dossiers », à côté des autres boutons bascule d’affichage/masquage, avec le raccourci Ctrl+Shift+E indiqué sur la ligne.
- Tetra vérifie sur GitHub si une version plus récente est disponible et se remplace lorsque le SHA-256 publié correspond. Les builds de préversion passent à la préversion suivante.
- Les détails des erreurs du nettoyage Excel, des vérifications de mise à jour et de la désinstallation de Tetra s’affichent désormais dans la langue d’affichage au lieu d’être toujours en anglais
- Les dates, les nombres et les cellules des feuilles de calcul respectent désormais la langue de l’interface : les dates complètes utilisent son ordre (15.03.2024 en allemand), les compteurs et les tailles de fichiers ses séparateurs (1.234.567 et 1,5 KB), et les aperçus de classeurs écrivent les pourcentages, les dates et les valeurs TRUE/FALSE comme Excel dans cette langue. La recherche dans les paramètres trouve aussi les lignes par synonymes dans toutes les langues, et `dm:heute` / `dm:aujourd'hui` fonctionnent comme mots-clés de date.
- Les messages d’erreur des emplacements distants (SFTP/WebDAV/téléphone) et des archives sont désormais entièrement traduits : leur motif ne reste plus en anglais, et quelques messages qui mentionnaient encore Arke affichent désormais Tetra.
- L’index de recherche de tout le PC est stocké à côté des paramètres, dans `%APPDATA%\Tetra`. Un index resté dans le dossier local y est déplacé au prochain démarrage.
- Fiabilité de l’index de recherche : lorsque trop de modifications arrivent en même temps ou qu’un dossier ne peut pas être entièrement énuméré, Tetra mémorise désormais qu’une reconstruction est nécessaire, même après un redémarrage, au lieu de laisser le point de contrôle ignorer les modifications manquantes, et une liste partielle de dossier ne marque plus comme supprimés les fichiers qu’elle n’a pas vus.
- Le programme d'installation n'exécute plus le Tetra déjà présent sur le PC avec les droits d'administrateur : il lui demande de se fermer en tant qu'utilisateur ayant lancé Setup, et une installation pour tous les utilisateurs hors de Program Files est désinstallée sans exécuter l'exe existant, de sorte qu'un exe remplacé ne peut pas obtenir les droits d'administrateur depuis Setup ou le désinstallateur.
- « Continuer à s'exécuter après la fermeture des fenêtres » est désormais désactivé par défaut pour les nouveaux profils ; Tetra s'ouvre assez vite sans rester en arrière-plan. Les réglages existants ne changent pas et l'interrupteur reste dans les Réglages et sur la page de premier lancement.
- Le sélecteur de langue (sur la page de bienvenue et dans Paramètres) place désormais l’anglais, le japonais, le coréen et le chinois en premier, après la langue du système.
- L’éditeur de disposition ne réorganise plus Accueil, Favoris, Ce PC ou Réseau. Ces éléments restent dans la barre des favoris. Avec les onglets en haut, l’ouverture de l’éditeur ne fait pas réapparaître l’ancienne colonne de gauche.
- Le bouton crayon « Modifier la disposition » de la ligne de navigation de chaque volet est masqué par défaut ; l’éditeur de disposition s’ouvre toujours depuis le menu de la barre du volet (« Modifier la disposition… »). Les fichiers de paramètres existants masquent le crayon une fois, puis conservent votre choix. Avec les onglets en haut, l’ancienne barre latérale gauche (Accueil, Favoris, Ce PC, Réseau) n’est plus affichée, de sorte que les volets de fichiers occupent toute la largeur ; les onglets verticaux restent inchangés.
- Faire glisser le logo Tetra dans la ligne de titre, l’en-tête d’onglet ou la barre latérale déplace la fenêtre.
- « Ouvrir les dossiers dans Tetra » n’inscrit plus Tetra à l’échelle de l’ordinateur à partir d’une installation par utilisateur et ne demande jamais d’approbation d’administrateur à cette fin : cette inscription aurait dirigé chaque compte vers un exe qu’un seul utilisateur peut remplacer. Les programmes exécutés en tant qu’administrateur continuent d’ouvrir l’Explorateur de fichiers pour une installation par utilisateur (Paramètres l’indique, et une installation pour tous les utilisateurs modifie ce comportement) ; l’inscription pour tous les utilisateurs précise désormais aussi qui peut démarrer et appeler la classe COM de Tetra au lieu de s’en remettre aux valeurs par défaut de l’ordinateur
- « Ouvrir les dossiers dans Tetra » s'enregistre désormais comme Maguro : Tetra ajoute son propre verbe aux dossiers et lecteurs de votre compte et en fait le verbe par défaut, au lieu d'écraser les verbes de dossier du shell et de déléguer à une classe COM. Un ancien enregistrement est migré automatiquement, en restaurant d'abord ce qui existait avant. Tetra ne lance plus non plus de processus de vérification, et les dossiers virtuels comme le Panneau de configuration et Ce PC restent dans l'Explorateur de fichiers. Win+E fonctionne comme avant, et l'enregistrement pour les programmes exécutés en tant qu'administrateur ne se fait toujours que via le bouton « Corriger ».
- Un nouvel onglet (Ctrl+T ou le bouton +) ouvre désormais l'Accueil, avec les favoris, les lecteurs et les fichiers récents à choisir, au lieu de la boîte « Aller au dossier ». La boîte et un onglet sur le dossier actuel restent disponibles dans Réglages › Onglets et barre latérale.
- Fermer un volet est plus facile : un × est désormais fixe à l’extrémité droite de la barre d’adresse de chaque volet de dossier. Avec plusieurs volets, il ferme ce volet ; quand c’est le seul volet de l’onglet, il ferme l’onglet (un onglet verrouillé reste, comme avec Ctrl+W). « Fermer le volet » a disparu de l’éditeur de barre d’outils, puisque le bouton n’a plus besoin d’être placé.
- Bureau, Téléchargements, Documents, Images, Musique et Vidéos de Ce PC dans les favoris peuvent désormais être masqués avec Masquer dans leur menu contextuel. Un dossier masqué reste dans Gérer les favoris, en atténué, où Afficher à nouveau dans son menu contextuel le ramène.
- Ce PC dans les favoris affiche désormais par défaut Bureau, Téléchargements, Documents, Images, Musique et Vidéos à côté de votre dossier utilisateur, avec leurs propres icônes.
- « Ouvrir les dossiers dans Tetra » ne s'enregistre désormais que pour votre compte. Activer ou désactiver ce réglage ne demande jamais d'approbation d'administrateur et n'écrit jamais pour tout l'ordinateur ; l'enregistrement pour les programmes exécutés en tant qu'administrateur ne se fait que via le bouton « Corriger » des réglages. Quand l'enregistrement existe déjà, Tetra ne réécrit plus sa classe COM et ne lance plus de processus de vérification à chaque démarrage, si bien que la protection des points de terminaison, comme Microsoft Defender, voit beaucoup moins d'activité de registre et de processus.
- Le canal nommé Tetra en arrière-plan n’accepte désormais que le même utilisateur Windows, et Tetra vérifie que le canal appartient bien à Tetra avant de lui envoyer un dossier ou une requête d’API. Si la sauvegarde enregistrée du gestionnaire de dossiers précédent est endommagée, Tetra s’arrête désormais et affiche une erreur au lieu de considérer silencieusement qu’il n’existe aucune sauvegarde et de perdre la trace du gestionnaire précédent.
- Durcissement issu d’une revue de la plateforme : un volume NTFS piégé ou corrompu ne peut plus épuiser la mémoire du service d’index, et une connexion qui plante ne le bloque plus. L’enregistrement ou la restauration du gestionnaire de dossiers est sérialisé entre les processus Tetra, et seuls les noms de fichiers des versions de Tetra comptent comme enregistrement de Tetra. Un dossier dont Tetra ne répond pas à temps à l’ouverture retourne à l’Explorateur de fichiers au lieu d’être perdu. L’installation ou la suppression du service d’arrière-plan est refusée tant qu’une DLL se trouve à côté de Tetra, qui n’en fournit aucune.
- Un fichier Markdown ou Office spécialement conçu ne peut plus bloquer ou faire planter l’aperçu : les citations et les listes profondément imbriquées sont aplaties au-delà d’une limite de profondeur, et les tableaux des documents conservent un nombre limité de colonnes et de niveaux d’imbrication. Le collage d’un contenu de Presse-papiers volumineux dans un champ de texte s’arrête désormais à une limite de longueur au lieu de bloquer la fenêtre, et les curseurs de taille des icônes et d’opacité de l’arrière-plan indiquent leur valeur numérique aux lecteurs d’écran, qui peuvent aussi les régler directement.
- Renforcement du distant et de l’aperçu : une liste WebDAV qui arrive au compte-gouttes expire désormais au lieu de retenir son thread ; renommer un fichier via SFTP ne peut plus remplacer un fichier créé entre-temps (là où le serveur le permet) ; un téléphone qui ne répond plus n’accumule plus de requêtes périmées derrière lui ; et les documents Office et livres EPUB dont le répertoire interne est démesuré sont refusés avant d’être lus.
- La saisie d’une adresse dans un volet d’un onglet fractionné déplace ce volet, même lorsque l’onglet est verrouillé. La zone vide sous les onglets permet de fermer tous les onglets déverrouillés et ne propose plus de développer l’arborescence des dossiers. Chaque onglet peut recevoir un nom qui reste affiché lorsque le dossier change.
- Les flèches de fractionnement de la barre de titre (dupliquer l’onglet à droite et en dessous) adoptent désormais votre couleur d’accentuation, adoucie au repos et pleine sous le pointeur, afin que les commandes de volet se détachent du reste de la barre d’outils. La modification de la couleur principale dans les paramètres les met également à jour.
- Dans le thème sombre, les flèches des boutons de division sont désormais presque noires sur la couleur principale claire, au lieu de blanches. Le thème clair conserve ses flèches blanches.
- Les boutons de division (ajouter un volet à droite ou en bas) sont désormais remplis de la couleur principale avec une flèche blanche, pour ressortir dans la barre de titre. Ils foncent légèrement au survol et restent gris à la limite de volets.
- Le fond rempli des boutons de division est désormais en retrait, ils ne paraissent donc plus plus grands que les autres boutons de la barre d'outils. La zone de clic et l'espacement restent identiques.
- Sur un onglet coloré sélectionné, le badge du nombre de volets, le bouton de verrouillage et le bouton de fermeture adoptent désormais la même couleur de premier plan blanche que le nom de l’onglet, afin de rester visibles sur le fond foncé.
- La sélection de plusieurs étiquettes dans la recherche affiche désormais les fichiers portant l'une d'entre elles, au lieu de seulement ceux qui les portent toutes. Il en va de même pour plusieurs termes `tag:` saisis dans le champ de recherche.
- L'image de marque est désormais Tetra partout : les images de points forts d'Arke ont disparu des Nouveautés, l'interface thaïe dit Tetra, et l'identifiant d'application Linux, l'entrée de bureau, l'action polkit, le service d'index, les paquets et `install.sh` sont ceux de Tetra (aucun dépôt de paquets n'est promis, car Tetra n'en a pas). Le rapport de problème ne propose plus l'adresse d'assistance d'Arke, et la documentation et l'installateur portent le nom Tetra. La mention « basé sur Arke » reste.
- Le téléchargement de la version se résume désormais à `Tetra.exe` (avec `Tetra.exe.sha256` et `Tetra.exe.minisig`), et les notes de version signées sont `notes.md` — sans version ni architecture dans les noms de fichiers. La version figure dans la balise de publication et dans la signature que vérifie le programme de mise à jour.
- Tetra a un nouveau logo : un tétraèdre sarcelle plié remplace la grille à quatre volets, dans la fenêtre, sur la barre des tâches et dans le programme d’installation.
- Faire glisser le logo Tetra dans la barre de titre déplace de nouveau la fenêtre, quel que soit l'emplacement des favoris. Avec la barre des favoris en haut ou à droite, toute la zone du logo ne pouvait pas être glissée, et à gauche, l'image du logo elle-même ne le pouvait pas.
- Correction d'un plantage dans l'éditeur de barre d'outils : glisser un bouton sur l'espace vide après la dernière carte le déplace désormais à la fin au lieu de fermer l'application.
- Dans l'éditeur de barre d'outils, survoler un bouton de la bande ou une carte de la palette affiche désormais son nom complet dans une info-bulle en dessous.
- « Ouvrir dans le terminal (administrateur) » affiche désormais le bouclier UAC bleu et or en entier partout où son icône apparaît : l'éditeur de barre d'outils, la barre de titre et les menus. Avant, seul le quart bleu du bouclier était dessiné, ce qui ressemblait à un éclair.
- L'icône de bouclier du terminal administrateur est désormais dessinée en une seule couleur comme les autres icônes de commande, au lieu de se détacher en bleu et or.
- La fermeture d’un onglet pendant une copie, un déplacement ou une suppression ne fait plus perdre la possibilité d’annuler : l’opération terminée est enregistrée même si son volet a disparu, et une tâche dont le résultat n’arrive jamais s’affiche comme inconnue au lieu de terminée. L’annulation ou l’échec en cours de route d’une opération Annuler ou Rétablir conserve les éléments restants annulables au lieu de les abandonner.
- Chaque bouton de la barre d’outils peut être déplacé ou supprimé. La couleur d’accentuation de Tetra est sarcelle, et l’interface utilise la police Pretendard JP fournie avec l’application. L’engrenage des paramètres ouvre d’abord un petit menu ; Paramètres… ouvre la page. Les espaces de travail enregistrés ont disparu. Les groupes imbriqués du gestionnaire de favoris restent sur une seule colonne. Le raccourci Alt+Z est de nouveau enregistré lorsqu’un autre programme libère la touche.
- Une version publiée sans signature de mise à jour n’est plus proposée comme mise à jour, au lieu d’être téléchargée puis refusée.
- Les recherches automatiques de mises à jour s’effectuent désormais au maximum une fois par jour — au démarrage ou pendant que Tetra reste ouvert, selon ce qui se produit en premier après un délai d’un jour — au lieu d’environ une fois par heure. La vérification manuelle fonctionne comme auparavant, à tout moment.
- Les mises à jour sont désormais vérifiées avec la clé de signature propre à Tetra : une mise à jour téléchargée n’est installée qu’avec une signature minisign valide émise par la clé intégrée à Tetra, vérifiée à nouveau avant l’installation, quel que soit le temps pendant lequel elle est restée en attente. Les téléchargements directs doivent provenir de GitHub et le téléchargement d’une mise à jour s’arrête à la taille indiquée par GitHub (512 Mio au maximum). Le README et les notes sur les modifications système décrivent désormais avec exactitude la recherche de mises à jour effectuée toutes les heures ; elle peut être désactivée dans Paramètres.
- Dans la question sur l'ouverture des dossiers de la page de bienvenue, « Ouvrir les dossiers dans Tetra » porte maintenant un badge « Recommandé », pour repérer facilement le choix suggéré. Rien n'est enregistré avant de le choisir ; garder l'Explorateur de fichiers reste le choix coché.

## 0.1.4 (2026-12-14)

### Nouvelles fonctionnalités

- Les étiquettes peuvent être choisies sous forme de pastilles dans le panneau de recherche pour trouver les fichiers qui les portent toutes (comme `tag:nom`). Dans Paramètres › Général › Données des paramètres, les étiquettes peuvent être réinitialisées aux cinq valeurs par défaut ; une étiquette par défaut qu'un fichier porte déjà est conservée et toutes les autres sont supprimées.
- Fermer un volet est plus simple : un × est fixe à l'extrémité droite de la barre d'adresse de chaque volet de dossier. Avec plusieurs volets, il ferme ce volet ; s'il est le seul de l'onglet, il ferme l'onglet. « Fermer le volet » a disparu de l'éditeur de barre d'outils.
- La Corbeille du menu Ce PC de la barre des favoris propose désormais « Vider la Corbeille » dans son menu contextuel, avec confirmation préalable.

### Corrections

- Cinq étiquettes de départ (Important, Travail, Personnel, Terminé, Archive) sont créées la première fois, y compris pour un profil existant sans étiquette ; supprimées, elles ne reviennent pas. La zone de recherche trouve les fichiers étiquetés avec `tag:nom`, et un clic droit sur la marque Tetra dans la ligne de titre n'affiche plus de menu vide.
- Faire glisser un bouton de la barre d'outils vers l'extrémité vide ne provoque plus de plantage.

## 0.1.3 (2026-12-14)

### Corrections

- « Ouvrir les dossiers dans Tetra » s'enregistre désormais comme Maguro : Tetra ajoute son propre verbe aux dossiers et lecteurs de votre compte et en fait le verbe par défaut, au lieu d'écraser les verbes de dossier du shell et de déléguer à une classe COM. Un ancien enregistrement est migré automatiquement, en restaurant d'abord ce qui existait avant. Tetra ne lance plus non plus de processus de vérification, et les dossiers virtuels comme le Panneau de configuration et Ce PC restent dans l'Explorateur de fichiers. Win+E fonctionne comme avant, et l'enregistrement pour les programmes exécutés en tant qu'administrateur ne se fait toujours que via le bouton « Corriger ».
- « Ouvrir les dossiers dans Tetra » ne s'enregistre désormais que pour votre compte. Activer ou désactiver ce réglage ne demande jamais d'approbation d'administrateur et n'écrit jamais pour tout l'ordinateur ; l'enregistrement pour les programmes exécutés en tant qu'administrateur ne se fait que via le bouton « Corriger » des réglages. Quand l'enregistrement existe déjà, Tetra ne réécrit plus sa classe COM et ne lance plus de processus de vérification à chaque démarrage, si bien que la protection des points de terminaison, comme Microsoft Defender, voit beaucoup moins d'activité de registre et de processus.
- L’arborescence affiche désormais les dossiers d’un serveur de fichiers : les lecteurs réseau, les partages récemment ouverts et les emplacements distants enregistrés sont des racines dans la colonne de l’arborescence, qui s’ouvre jusqu’au dossier actuel comme sur un disque local. L’arborescence de la barre latérale suit aussi les dossiers réseau sous Réseau.

## 0.1.2 (2026-12-14)

### Corrections

- Les nouveautés sont désormais disponibles dans les dix langues : les journaux des modifications en allemand, espagnol, français, portugais brésilien et russe sont entièrement traduits au lieu d’afficher l’anglais par défaut, et chaque modification future devra être traduite dans les neuf autres langues avant publication
- La date de prise de vue d’une photo dans l’aperçu et dans Propriétés suit l’ordre de date de la langue de l’interface, au lieu d’afficher systématiquement l’année en premier
- Les pourcentages — zoom, échelle de l’interface, opacité de l’arrière-plan — s’écrivent avec l’espace française avant le signe %

## 0.1.1 (2026-12-13)

### Corrections

- Le téléchargement de la version s'appelle désormais simplement `Tetra.exe` (et `notes.md` pour les notes), sans version ni architecture dans le nom. La mise à jour automatique cherche ces noms fixes à partir de cette version.
- Les détails d'erreur sont traduits dans les dix langues : nettoyage Excel, extraction d'archives, erreurs distantes (SFTP/WebDAV) et messages de mise à jour/suppression ne mélangent plus l'anglais aux autres langues.
- What's new, l'installateur et la description du service d'index parlent désormais les dix langues au lieu de retomber sur l'anglais ou le chinois.
- Les dates, les nombres et les mots-clés de recherche suivent la langue de l'interface.

## 0.1.0 (2026-12-13)

Première version stable de Tetra. Tetra est un explorateur de fichiers pour Windows, conçu comme un fork de [Koimsurai/Arke](https://github.com/Koimsurai/Arke) — merci à l’auteur et aux contributeurs d’Arke pour la base rapide et solide sur laquelle il s’appuie. La numérotation des versions recommence à 0.1.0 pour Tetra lui-même ; les versions bêta antérieures reprenaient celle d’Arke (0.13.0-beta.x).

### Nouvelles fonctionnalités

- Jusqu’à quatre volets côte à côte (1, 2 horizontaux, 2 verticaux, 2x2, 3), chacun avec ses propres onglets
- Groupes de favoris à organiser librement, ainsi qu’une fenêtre contextuelle de favoris façon marque-pages de navigateur avec Ctrl+Alt+D
- Onglets verticaux, couleurs d’onglets et verrouillage des onglets depuis le menu contextuel de l’onglet
- Colonne d’arborescence des dossiers (Ctrl+Shift+E) qui suit le volet actif
- Panier de fichiers : collecte de fichiers depuis n’importe où, par glisser-déposer sur sa fenêtre
- Comparaison de dossiers (Ctrl+Shift+D) avec les badges « Plus récent » / « Uniquement ici »
- Écran de bienvenue au premier lancement avec choix de la langue ; les sélecteurs de langue affichent en premier l’anglais, le japonais, le coréen et le chinois
- Mises à jour automatiques signées : Tetra n’installe que les mises à jour accompagnées d’une signature minisign valide, émise par la clé de mise à jour propre à Tetra, avec une vérification au plus une fois par jour

**Updating from a beta**

Les versions bêta (0.13.0-beta.13 et antérieures) font confiance à une clé de signature différente et ne peuvent donc pas se mettre à jour automatiquement vers 0.1.0. Téléchargez l’exe depuis la page de la version et remplacez manuellement votre `tetra.exe` actuel une seule fois. À partir de 0.1.0, la mise à jour automatique fonctionne de nouveau.

## 0.12.3 (2026-12-10)

### Corrections

- Les programmes ouverts depuis Arke après sa propre mise à jour, ou après son installation, ne se ferment plus d’eux-mêmes (Firefox se fermait quelques secondes plus tard) : Arke lancé par le programme d’installation démarre de nouveau comme depuis le menu Démarrer (#414)
- Avec « Le dernier dossier » comme emplacement de démarrage, les onglets épinglés sont restaurés après la fermeture et la réouverture d’Arke (#1107)
- Le collage de fichiers copiés hors d’une machine virtuelle patiente tant qu’ils continuent d’arriver, même si la machine virtuelle les écrit d’abord sous un autre nom (#678)
- Le paramètre de format de date affiche désormais l’heure comme exemple, au format utilisé par votre PC pour les dates, au lieu d’une date fixe
- Le logo Arke dans le coin supérieur gauche et l’espace qui l’entoure permettent aussi de déplacer la fenêtre en la faisant glisser, ce qui permet de ramener une fenêtre poussée en grande partie au-delà du bord droit (#1116)
- F2 juste après avoir cliqué sur un favori dans la barre latérale renomme le favori, comme dans l’Explorateur de fichiers, lorsque rien n’est sélectionné dans la liste (#1045)
- Lors de l’exécution sous un autre compte, le thème « Système » d’Arke suit le bureau sur lequel il est affiché, les Paramètres précisent que le mode arrière-plan ne s’applique pas dans ce cas, et le libellé russe du paramètre de démarrage est correct et davantage de mots permettent de le trouver dans chaque langue (#1118)
- La liste des polices dans les Paramètres possède une barre de défilement, comme les autres longues listes (#1136)
- Ctrl+Up, Ctrl+Down, Ctrl+Home et Ctrl+End (ainsi que Ctrl+Left et Ctrl+Right dans les vues sous forme d’icônes) déplacent le curseur sans modifier la sélection, ce qui permet de sélectionner au clavier des éléments non adjacents avec Ctrl+Space (#1160)
- Après l’ouverture d’Arke par Win+E, relâcher la touche Windows n’ouvre plus un lanceur configuré pour s’ouvrir avec la touche Windows seule, comme Raycast (#1143)
- La suppression vers la Corbeille sur un lecteur dont la corbeille contient un très grand nombre d’éléments ne reste plus bloquée sur « Préparation en cours » pendant qu’Arke compte son contenu : la suppression est confiée à Windows jusqu’à la fin du comptage, Annuler fonctionne pendant ce temps, et un comptage interrompu par la fermeture d’Arke reprend où il en était la fois suivante (#1163)
- La suppression définitive d’un gros dossier comme `node_modules` ne sature plus le lecteur au point de bloquer les autres programmes : Arke utilise moins de threads simultanés lorsque davantage ne ferait qu’allonger la file d’attente du lecteur, les utilise tous lorsque le lecteur suit, et laisse passer en priorité les opérations disque des autres programmes (#1032)
- Arke ne vous empêche plus de déplacer, renommer ou supprimer un dossier en indiquant qu’il est « en cours d’utilisation » parce qu’un onglet ou un dossier développé affiche encore un de ses sous-dossiers (#1131)
- Le premier clic droit après le démarrage d’Arke n’affiche plus deux fois les commandes d’un programme sous « Plus d’options », une fois sous forme de lignes et une fois dans son propre sous-menu, comme le faisaient celles de Bandizip (#941)
- Un fichier situé dans la version précédente d’un partage (un dossier `@GMT-` issu de Versions précédentes) s’ouvre dans l’application associée au lieu d’être pris pour un dossier (#1125)
- L’extraction d’une archive RAR via l’outil tar intégré à Windows n’échoue plus lorsque tar se contente d’avertir pour des entrées qu’il a transmises intactes, et lorsqu’Arke ne peut pas lire le flux, le message indique où la lecture a échoué au lieu d’énumérer les avertissements de tar
- L’Accueil affiche les notifications des actions qui y sont effectuées, par exemple l’échec de l’éjection d’un lecteur depuis sa carte, qui restaient auparavant masquées derrière cette page
- Lorsqu’un lecteur ne peut pas être éjecté parce qu’un programme l’utilise, la notification propose Réessayer et « Éjecter avec Windows », ce qui permet à Windows de demander s’il faut forcer l’éjection, comme le fait la commande Éjecter de l’Explorateur de fichiers
- Les fichiers glissés depuis un autre programme, par exemple depuis un dossier zip dans l’Explorateur de fichiers, ne sont plus ignorés lorsqu’ils sont déposés juste après une saisie dans Arke (par exemple après avoir nommé un nouveau dossier)
- L’ouverture d’un partage réseau n’indique plus qu’il est impossible de s’y connecter alors qu’il s’ouvre normalement, comme sur un PC dont le pare-feu ou le proxy bloque la vérification rapide du serveur propre à Arke (#1161)
- Lors de la modification de la disposition, l’Étagère ne semble plus pouvoir être déplacée seule : elle se déplace avec les Favoris, et la faire glisser ne faisait rien (#1027)
- Le renommage simultané de plusieurs éléments les nomme comme le fait l’Explorateur de fichiers : aucun numéro lorsqu’aucune paire ne partage une extension, sinon, numéros comptés au sein de chaque extension (#1173)
- La signature d’une mise à jour téléchargée est revérifiée juste avant son installation, même si elle a attendu un redémarrage
- Le service d’indexation en arrière-plan exclut les mêmes dossiers du suivi des modifications en direct et de l’énumération initiale, et n’envoie que votre propre profil lorsqu’il ne peut pas déterminer où se trouvent les profils
- Les emplacements WebDAV suivent eux-mêmes les redirections d’un serveur, uniquement au sein du même serveur, et jamais de https vers http
- Les mots de passe mémorisés pour les emplacements SFTP et WebDAV sont enregistrés pour le schéma, le nom d’utilisateur, le serveur et le port de l’emplacement, et non pour le serveur seul. Un mot de passe enregistré auparavant est conservé pour l’unique emplacement enregistré sur son serveur ; sinon, il est redemandé une fois
- Les éléments qu’un serveur SFTP ou WebDAV ou un téléphone répertorie avec un nom qui n’en est pas un (vide, `..`, ou contenant `/` ou `\`) sont ignorés, et la suppression d’un dossier sur un serveur ne va jamais au-delà du dossier lui-même
- L’extraction s’arrête avec « disque plein » avant de laisser le lecteur sans espace, et un élément qui contient plus que ne l’indique son archive arrête l’extraction à cet endroit
- Faire glisser la zone de recherche de la barre de titre déplace aussi la fenêtre dans les pages Accueil, Corbeille et Paramètres, comme dans un dossier
- L’agrandissement ou le redimensionnement de la fenêtre dans Accueil, la Corbeille ou les Paramètres maintient la zone de recherche de la barre de titre centrée, au lieu de la laisser à son emplacement précédent
- Les éléments qu’Arke vient de créer, de copier ou de déplacer dans le dossier affiché y apparaissent même lorsque Windows ne signale pas le changement, au lieu de n’apparaître qu’après F5 (#1130)
- Dans le mode d’affichage Icônes avec groupement, un rectangle de sélection tracé loin vers le bas dans un long dossier sélectionne les éléments qu’il recouvre, et non ceux situés une ligne ou plus au-dessus (#1182)
- Le passage d’une image à l’autre dans Quick Look avec les touches fléchées conserve l’image affichée jusqu’à ce que la suivante soit prête, sans flash blanc ou noir entre les deux (#1184)
- Mise à jour des bibliothèques utilisées pour l’authentification SFTP afin d’intégrer leurs derniers correctifs
- Lorsque l’option « Développer les dossiers dans la liste » est activée, les dossiers contenus dans un dossier développé affichent leur taille dans le mode Détails au lieu de laisser la cellule vide (#1193)

## 0.12.2 (2026-12-09)

### Corrections

- L’exécutable est environ 3 Mo plus petit
- Une commande du menu Windows s’exécute même si l’extension de menu d’un autre programme a planté pendant que le menu était ouvert, au lieu d’indiquer que le menu Windows a été fermé (#949)
- Lors de la copie ou du déplacement d’un fichier de plus de 4 Go vers un lecteur FAT32, un message indique que FAT32 ne peut pas le contenir, au lieu d’afficher un code d’erreur (#1015)
- Avec l’option « Ouvrir les dossiers dans Arke » activée, `control fonts` ouvre la page Polices au lieu du dossier Documents (#1003), et les emplacements qu’Arke confie à l’Explorateur de fichiers, comme les dossiers d’un téléphone, ne reviennent plus dans Arke (#913)
- Lecteurs d’écran : appuyer sur Extraire sans mot de passe ramène au champ de mot de passe, et une erreur survenant lors de la désinstallation d’Arke est lue à voix haute
- « Plus d’options » sur un fichier contient aussi les commandes d’applications que Windows omet de son menu classique bien qu’elles concernent tous les fichiers, comme l’analyse de Bitdefender, qui n’était proposée que pour les dossiers (#809), ou celles de Kaspersky et QQ (#1047)
- Win+E devrait ouvrir Arke sur davantage de PC où Windows l’envoie directement vers l’Explorateur de fichiers : Arke tient désormais aussi compte de l’appui sur la touche Windows qu’il a détecté lui-même. Si l’Explorateur de fichiers s’ouvre encore, le journal indique si la touche E est parvenue à Arke (#34)
- La fermeture de la dernière fenêtre ou le fait de quitter pendant une copie ou un déplacement n’interrompt plus l’opération en laissant un fichier incomplet : Arke la termine, puis se ferme (#1078)
- Lorsque la langue est définie sur Système, Arke suit la langue d’affichage de Windows au lieu du format régional. Si ces deux paramètres diffèrent sur votre PC, la langue d’Arke change ; choisissez-en une dans Paramètres pour conserver l’ancienne (#1076)
- Lorsque vous n’avez pas l’autorisation d’ouvrir un dossier, un message l’indique au lieu d’afficher un numéro d’erreur (#1069)
- La connexion aux emplacements SFTP peut se faire avec un fichier de clé RSA (format OpenSSH ou PEM non chiffré, 2048 bits ou plus) (#1030)
- Arke exécuté en tant qu’administrateur avec le mot de passe d’un autre compte continue de s’exécuter sous ce compte, au lieu de redémarrer sous celui de l’utilisateur connecté (#1036)
- Les icônes de dossiers personnalisées et les autres icônes n’ont plus de bord blanc (#1093)
- Les lecteurs masqués par la stratégie Windows (NoDrives) le sont aussi dans Arke, comme dans l’Explorateur de fichiers (#1088)
- Les sections de la barre latérale placées sous les onglets se trouvent juste en dessous, au lieu d’être en bas de la fenêtre (#1091)
- Ouvrir dans Terminal ouvre Windows Terminal même lorsque son alias wt.exe est désactivé, et choisit PowerShell 7 avant Windows PowerShell en l’absence de Windows Terminal (#1094)
- La suppression définitive d’un dossier contenant de nombreux sous-dossiers, comme `node_modules`, est plusieurs fois plus rapide sur un SSD : sur un PC de test, 60,000 fichiers dans 6,000 dossiers ont été supprimés en 3 s au lieu de 21 (#1032)
- Arke sollicite beaucoup moins souvent les clients de synchronisation tels que Nutstore à propos des fichiers d’un dossier cloud, ce qui pouvait les maintenir occupés et ralentir l’ouverture de fichiers par d’autres programmes à cet emplacement (#1059)
- Vider la Corbeille et Restaurer tout dans la barre latérale demandent confirmation sur place, au lieu d’ouvrir d’abord la Corbeille (#1057)
- « Toujours conserver sur cet appareil » et « Libérer de l’espace » fonctionnent avec des fichiers aux chemins très longs (#1010) et sont retentés pendant un moment lorsque le programme de synchronisation refuse (#1035)
- Une copie que Windows finalise encore affiche « Finalisation… » au lieu de « 100% terminé » (#1058)
- Le menu contextuel omet le sous-menu d’un programme lorsque tout son contenu figure déjà dans le menu adjacent, comme celui de Bandizip (#941)
- Le renommage d’une vignette de la barre latérale ne déplace plus son icône, et cliquer ailleurs conserve le nouveau nom (#1045)
- Les favoris ne s’estompent plus lors du défilement dans la barre latérale (#1055)
- Les dossiers d’un téléphone contenant de nombreux fichiers s’ouvrent beaucoup plus rapidement, et les photos et vidéos d’un téléphone affichent des miniatures (#1009)
- Les images et les PDF dont Arke ne peut pas créer de miniature affichent celle générée par Windows ou par un programme de création de miniatures installé (#751)
- Les fichiers glissés hors d’une discussion WeChat ne sont plus en lecture seule à l’arrivée (#482)
- La flèche des raccourcis est aussi petite que dans l’Explorateur de fichiers pour les icônes moyennes et plus grandes (#851)
- L’exclusion d’un dossier de la recherche n’interrompt plus celle-ci : l’index continue de répondre pendant sa mise à jour, et la liste des dossiers en cours de traitement dans Paramètres reste en place
- Le message de progression d’une copie ou d’un déplacement affiche d’abord le temps restant, afin qu’il ne soit jamais tronqué, et un clic dessus ouvre la liste des opérations sur les fichiers
- Les paramètres d’apparence sont plus clairs : le nom de la couleur d’accentuation est affiché à côté du titre au lieu d’être à côté de Personnalisé (#957), et la teinte d’arrière-plan assortie à la zone des fichiers est indiquée comme telle (#960)
- Les images et icônes agrandies au-delà de leur taille d’origine ne présentent plus de fine ligne sur leur bord
- Paramètres › Recherche permet de trouver les dossiers à exclure par nom : saisissez une partie du nom et choisissez le dossier, ou collez un chemin
- Les emplacements réseau qui pointent vers un serveur entier apparaissent dans la barre latérale et s’ouvrent sur ses partages (#938)
- Le collage de fichiers copiés hors d’une machine virtuelle attend qu’ils soient arrivés au lieu d’échouer (#678)
- Un bouclier dans la barre de titre signale qu’Arke s’exécute en tant qu’administrateur et explique pourquoi les dossiers s’ouvrent alors dans des fenêtres distinctes (#955)
- La fermeture d’Arke ne génère plus d’erreur « Handle de fenêtre non valide » dans le journal (#934)
- En chinois simplifié, le nom d’un nouveau fichier texte ne contient plus d’espace (#921)
- Le menu contextuel d’un fichier ne contient plus la commande « Ajouter à Favoris » de Windows, qui l’ajoute à l’Accueil de l’Explorateur de fichiers et non aux favoris d’Arke (#666)

## 0.12.1 (2026-12-08)

### Corrections

- Le menu contextuel n’affiche plus deux fois la même chose : les commandes Nouveau et Ouvrir dans Terminal de Windows disparaissent d’« Afficher plus d’options », Arke ayant les siennes dans son menu, et une ligne ajoutée de deux façons par un programme ne s’affiche qu’une fois. Nouveau contient désormais aussi les types ajoutés par les applications du Store, comme l’image bitmap de Paint, et Nouveau › Raccourci ouvre l’assistant de Windows au lieu de laisser un raccourci vide (#702) (#853) (#941)
- La fermeture d’une fenêtre libère sa mémoire. Chaque fenêtre fermée avec son bouton de fermeture ou Alt+F4 conservait auparavant environ 30 Mo de mémoire et 90 Mo de mémoire graphique tant qu’Arke s’exécutait dans la zone de notification (#986) (#658)
- L’aperçu d’un fichier texte contenant de très longues lignes, comme un fichier JSON sur une seule ligne, est fluide (#951)
- Correctifs mineurs : les fichiers déposés sur un dossier dans les résultats de recherche sont placés dans ce dossier ; une copie collée à côté de l’original est sélectionnée ; Esc annule un glisser-déposer lorsque Ctrl est enfoncé ; Shift+Left et Shift+Right étendent la sélection dans les vues sous forme d’icônes (#990) ; le renommage avec les extensions masquées ignore les espaces saisis à la fin (#998) ; la fenêtre peut être déplacée pendant qu’une question est ouverte (#996) ; les boutons de la barre latérale ne chevauchent plus les onglets en haut (#985) ; Paramètres affiche Win+E comme désactivé tant qu’Arke n’ouvre pas les dossiers ; un démarrage lent n’ouvre plus de deuxième fenêtre (#933)
- La suppression vers la Corbeille vérifie d’abord que votre dossier dans celle-ci est bien le vôtre, et non un lien ou celui d’un autre utilisateur ; sinon, elle confie la suppression à Windows. C’est important sur un PC utilisé par plusieurs personnes
- Les déplacements et copies vers et depuis des serveurs SFTP et WebDAV sont plus sûrs : les fichiers dont les noms sont identiques sous Windows (A.txt et a.txt) arrivent tous avec un nom qui leur est propre, un fichier en cours de remplacement reste en place jusqu’à ce que le nouveau soit complet, et un dossier déplacé n’est supprimé qu’une fois que tout ce qu’il contient a été copié
- arke --restore-explorer fonctionne aussi depuis une copie portable, si l’installation d’Arke qui ouvrait les dossiers a été supprimée
- Arke ouvre une fenêtre plus rapidement lorsqu’il s’exécute en arrière-plan : il repasse à pleine vitesse dès qu’une fenêtre est demandée (#933)
- L’annulation d’une copie ou d’un déplacement l’arrête immédiatement, même au milieu d’un fichier volumineux (#1005)
- Un emplacement réseau qui contient un raccourci vers lui-même s’ouvre, au lieu de passer sans cesse d’un dossier à l’autre (#1007)
- Le journal utilise l’heure de votre PC au lieu de l’UTC et indique pourquoi Win+E a ouvert l’Explorateur de fichiers (#34)
- Les fichiers qu’un logiciel de sécurité empêche la copie rapide d’Arke de lire sont copiés par Windows à la place, avant qu’Arke ne demande des droits d’administrateur (#993)
- Le paramètre « Copie rapide » explique ce qu’il fait (#961)
- Les lecteurs d’écran énoncent chaque option de la boîte de dialogue des noms déjà utilisés et indiquent que Continuer lance la copie ou le déplacement
- Les archives fractionnées s’ouvrent : les ensembles .7z.001 et .zip.001, ainsi que les .zip avec des parties .z01

## 0.12.0 (2026-12-07)

### Points forts

- **Éditeur de disposition** : dans le nouvel éditeur de disposition, vous faites glisser les boutons de la barre de volet et les sections de la barre latérale directement dans la fenêtre. Tout ce que vous masquez peut toujours être réaffiché. (#521, #614, #646, #648) <!-- media: layout-editor -->
- **Vue Photos** : une nouvelle vue Photos (Ctrl+Shift+9) dispose les images en colonnes serrées selon leur forme, sans en rogner aucune. (#289) (#962) <!-- media: photo-wall -->
- **Nouvelles langues** : Arke est désormais aussi disponible en russe, en français et en coréen, selon la langue d’affichage de Windows ou votre choix dans Paramètres. (#877) (#906) (#631) <!-- media: languages -->
- **Nouveaux Paramètres** : Paramètres se compose désormais de onze pages mieux ordonnées qui signalent vos modifications, avec un ↺ pour rétablir chaque réglage. <!-- media: settings -->

### Nouvelles fonctionnalités

- L’API d’intégration dispose d’une nouvelle commande `search` : les scripts et lanceurs peuvent rechercher dans tout l’ordinateur avec la syntaxe de recherche propre à Arke et obtenir les chemins correspondants, dans l’ordre où la recherche de Ce PC les affiche (#432).
- Le menu contextuel d’un onglet propose « Fermer les onglets à droite » (lorsque les onglets sont dans la barre latérale, « Fermer les onglets en dessous ») et « Fermer les onglets en double », qui ferme les onglets affichant le même dossier qu’un onglet précédent, en conservant le premier de chaque groupe (et l’onglet actif) ; les onglets épinglés restent ouverts dans les deux cas. Lorsque vous fermez plusieurs onglets d’affilée à la souris dans la barre d’onglets, la largeur des autres onglets est conservée jusqu’à ce que le pointeur quitte la barre, afin que le bouton de fermeture de l’onglet suivant se trouve juste sous le pointeur. Un onglet épinglé peut recevoir un nom propre depuis son menu contextuel (Renommer) : il s’affiche à la place du nom du dossier, est conservé avec l’épinglage, et un nom vide rétablit le nom du dossier. Le survol d’un onglet épinglé affiche son nom complet, et un lecteur d’écran l’annonce comme épinglé. (#457) (#440) (#488) (#873)
- La vue par défaut des nouveaux onglets dans Paramètres propose désormais des icônes très grandes, grandes, moyennes et petites, ainsi que les modes Détails et Colonnes (#477)
- Une colonne Dimensions pour la vue Détails, non affichée par défaut : un clic droit sur l’en-tête (ou Paramètres) permet d’afficher la largeur et la hauteur de chaque image, par exemple « 4000 × 3000 ». Elle peut être triée par nombre de pixels, et les dimensions sont lues en arrière-plan dans les en-têtes des images, uniquement pour les lignes visibles (#151)
- Un nouveau commutateur dans Paramètres › Menu contextuel place les éléments ajoutés par Windows et d’autres programmes dans le menu principal lui-même, sous une ligne de séparation, au lieu de les laisser dans « Afficher plus d’options » : les lignes propres à Arke s’affichent immédiatement, des lignes vides réservent la place des autres pendant leur lecture afin que le menu ne bouge pas et, la première fois, un bandeau en haut indique qu’elles peuvent être épinglées. « Afficher plus d’options » contient désormais aussi les commandes que les applications ajoutent uniquement au nouveau menu contextuel de Windows 11, comme la commande « Analyser » d’un antivirus, et ne répète plus la commande « Ouvrir dans Terminal » de Windows, que le menu d’Arke possède déjà ; les commandes de menu contextuel que vous avez bloquées pour l’Explorateur de fichiers (sous Shell Extensions\Blocked, comme le font les outils de menu contextuel) en restent également exclues. Comme dans l’Explorateur de fichiers, le menu ne répertorie les commandes de Windows réservées à Shift, comme « Ouvrir une fenêtre de commande ici », que lorsqu’il est ouvert avec Shift enfoncé (un clic droit ou Shift+Menu) ; Shift+F10 ouvre le menu habituel. (#809) (#702) (#731)
- Le programme d’aperçu pour Space dispose d’un nouveau paramètre « Message lors du changement de sélection » : pendant que son aperçu est ouvert, le passage à un autre fichier envoie ce message au canal du programme (avec le nouveau fichier dans `{file}`), afin que l’aperçu suive la sélection.
- Dans les vues sous forme d’icônes (icônes moyennes et plus grandes), un dossier contenant des images affiche désormais les deux premières intégrées à son icône, comme le fait l’Explorateur de fichiers. Seuls les disques locaux sont lus, et rien ne change lorsque « Afficher les miniatures » est désactivé. (#324) (#705)
- Davantage de fichiers affichent une miniature : les livres EPUB montrent leur couverture, les très grandes images (comme un PNG de 70 Mo) une miniature au lieu d’une simple icône, et les fichiers des types pour lesquels Windows dispose d’un fournisseur de miniatures, comme les documents Word et Excel avec macros, les dessins Visio et les polices, affichent leur miniature dans les vues sous forme d’icônes comme dans l’Explorateur de fichiers ; un fichier pour lequel Windows n’en génère pas conserve son icône. (#748) (#824) (#777)
- Lorsque le service en arrière-plan est installé, la recherche dans Ce PC trouve les fichiers et dossiers dans OneDrive et Dropbox, y compris ceux disponibles uniquement en ligne, sans rien télécharger. La recherche globale ne réanalyse plus un dossier à chaque modification de son contenu : un énorme dossier auquel un programme ajoute sans cesse des éléments (des centaines de milliers de fichiers) est examiné environ une fois par minute au lieu de toutes les quelques secondes, ce qui met fin à l’activité disque constante et aux fluctuations de la mémoire, et les nouveaux fichiers qui s’y trouvent sont toujours détectés immédiatement. Paramètres › Recherche affiche désormais un état de l’index : le nombre d’éléments de chaque lecteur, la date de sa dernière modification et les dossiers qui ont le plus changé au cours de la dernière heure, chacun avec un bouton pour l’exclure de la recherche. (#827) (#884)
- Arke est désormais aussi disponible en russe, en français et en coréen, selon la langue d’affichage de Windows ou votre choix dans Paramètres. (#877) (#906) (#631)
- Dans l’éditeur de disposition, la liste des fichiers s’estompe, chaque région réorganisable est entourée d’un cadre et dotée d’une étiquette, chaque bouton de navigation peut être déplacé entre la rangée supérieure de la barre latérale et la barre de volet et, avec les onglets en haut, deux illustrations permettent de choisir si la barre d’onglets est placée dans la barre de titre. Les éléments masqués restent estompés à leur place et réapparaissent d’un clic, et une corbeille rouge masque ce que l’on y dépose et indique ce qu’elle ne peut pas accepter. Terminé conserve les modifications, Esc ou Annuler rétablit tout, et Tout réinitialiser restaure l’ensemble de la disposition. Ouvrez-le avec le stylet à côté d’Actualiser, « Modifier la disposition… » dans le menu d’un bouton de la barre de volet, ou « Modifier la disposition » dans la palette de commandes ; il est aussi utilisable au clavier.
- Dans le nouvel éditeur de disposition, vous faites glisser les boutons de la barre de volet et les sections de la barre latérale directement dans la fenêtre. Tout ce que vous masquez peut toujours être réaffiché. (#521, #614, #646, #648)
- Dans l’éditeur de disposition, la barre de volet affiche chaque bouton à sa place et peut être prévisualisée telle qu’elle apparaît sans sélection, avec des fichiers sélectionnés ou en vue fractionnée ; les deux volets d’un onglet fractionné s’affichent, les éléments glissés gardent leur apparence tandis que les autres s’écartent, et le survol d’un élément affiche son nom juste en dessous. Sans l’éditeur, un clic droit sur un bouton de la barre de volet propose Déplacer à gauche, Déplacer à droite et Masquer, ou sur le titre d’une section de la barre latérale (onglets compris) propose Déplacer vers le haut et Déplacer vers le bas ; vous pouvez aussi appuyer sur Shift+Alt avec Left ou Right, ou Up ou Down, sur l’élément ; les sections déplacées sous les onglets obtiennent leur propre liste en dessous. Précédent, Suivant et Actualiser peuvent être déplacés de la rangée supérieure de la barre latérale vers le début de la barre de chaque volet, où les boutons de chaque volet parcourent son propre historique : cliquez avec le bouton droit sur Précédent ou Suivant et choisissez « Déplacer vers la barre de volet » (« Déplacer vers la barre latérale » les ramène), et Actualiser peut être masqué depuis son menu contextuel. Les raccourcis clavier et les commandes de menu d’un bouton masqué continuent de fonctionner ; les boutons masqués reviennent via « Afficher les éléments masqués » dans le menu contextuel de la barre de volet, et les sections masquées via la même commande dans les menus contextuels de la barre latérale, ce qui remplace les cases à cocher de Paramètres › Barre latérale et Accueil ; « Réinitialiser la barre de volet » et « Réinitialiser les sections de la barre latérale » les rétablissent dans leur état antérieur, avec Annuler. Paramètres › Apparence contient Modifier la disposition, Réinitialiser la disposition (avec Annuler) et les éléments masqués dans les barres d’outils et la barre latérale, chacun avec un bouton Afficher ; « Modifier la disposition… » figure aussi dans le menu contextuel de l’espace vide de la barre latérale, de l’espace vide de la barre d’onglets et de toute la barre de volet ; Tout réinitialiser dans Paramètres conserve votre agencement. Avec les onglets en haut et toutes les sections de la barre latérale masquées, la barre latérale disparaît : Paramètres passe dans la rangée de titre et les boutons de navigation dans la barre de volet, y compris celui d’Accueil. (#614, #646) (#521, #648) (#707)
- La saisie dans la liste des fichiers avec une méthode d’entrée chinoise, japonaise ou coréenne permet désormais d’atteindre un élément correspondant, comme dans l’Explorateur de fichiers : le texte en cours de composition s’affiche dans une petite zone sous l’élément sélectionné, et le texte validé sélectionne le premier élément dont le nom commence par celui-ci.
- Shift+Alt avec les touches fléchées déplace un favori sur Accueil ou dans la barre latérale, ou une commande épinglée dans Paramètres › Menu contextuel, selon le déplacement de la touche fléchée seule : d’une place, ou d’une rangée vers le haut ou le bas parmi les cartes d’Accueil. Shift+Alt+Home ou End le déplace à la première ou à la dernière place. Le focus clavier reste dessus et les lecteurs d’écran indiquent sa nouvelle position. Dans Paramètres › Menu contextuel, les commandes Windows épinglées et les programmes d’« Ouvrir avec » sont aussi accessibles avec Tab et supprimables avec Delete, comme avec leur bouton Supprimer ; le focus clavier passe ensuite à la rangée suivante. (#836)
- Le menu contextuel d’un dossier et la palette de commandes proposent désormais « Ouvrir dans un volet fractionné », qui ouvre le dossier de l’autre côté de l’onglet et fractionne d’abord l’onglet s’il ne l’est pas ; la commande n’a aucun raccourci clavier tant que vous ne lui en attribuez pas un dans Paramètres
- La commande « Ouvrir avec » du menu contextuel d’un fichier est un sous-menu, comme dans l’Explorateur de fichiers : les applications que Windows propose pour le type du fichier, celles que vous avez ajoutées dans Paramètres, puis « Choisir une autre application » ; elle conserve sa touche d’accès, et la commande « Ouvrir avec » de Windows n’est plus répétée sous « Afficher plus d’options ». Le menu « Nouveau » d’un dossier répertorie la même chose que celui de l’Explorateur de fichiers : Dossier, Raccourci (l’assistant de raccourci de Windows) et tous les types de fichiers ajoutés par vos programmes, comme les documents Word ou les classeurs Excel, et le nouveau fichier est créé en mode renommage, comme c’était déjà le cas pour le document texte. Les lettres du menu correspondent à celles de l’Explorateur de fichiers : Ouvrir avec H, Copier en tant que chemin d’accès A, Ajouter aux favoris Q, Ouvrir ou Afficher dans l’Explorateur de fichiers Windows X partout, et dans « Nouveau », Dossier F et Raccourci S ; Ajouter à l’étagère passe à L. Comme dans l’Explorateur de fichiers, la rangée de boutons Couper, Copier, Renommer et Supprimer se trouve en haut lorsque le menu s’ouvre vers le bas et en bas lorsqu’il doit s’ouvrir vers le haut, afin d’être toujours près du pointeur. Les épingles à côté des commandes épinglées en haut du menu ne s’affichent que sur la ligne sous le pointeur ou le focus clavier, au lieu de former une colonne d’épingles le long du menu. (#821) (#735) (#702) (#671) (#822)
- Lorsqu’une image ou du texte se trouve dans le presse-papiers (et aucun fichier), le collage crée désormais un fichier dans le dossier : un .png pour une image, un .txt UTF-8 pour du texte, nommé d’après la date et l’heure (#675)
- La barre d’adresse se termine désormais par un bouton ⌄ (aussi Alt+Down ou F4 lors de la saisie d’un chemin) qui liste les 20 derniers dossiers visités ou saisis, du plus récent au plus ancien, sans doublon, avec une ligne pour les effacer
- Dans le mode Photos, la barre supérieure indique le mois en cours de consultation et ouvre une liste des mois pour y accéder directement ; les années apparaissent le long de la barre de défilement pendant le défilement, Ctrl+wheel redimensionne les images, le renommage, la suppression ou l’ajout d’images ne déplace que la colonne concernée, et le mode d’affichage et la taille des images sont mémorisés pour chaque dossier (#289)
- Un nouveau mode Photos (Ctrl+Shift+9) dispose les images en colonnes rapprochées, selon leurs proportions d’origine, sans aucun recadrage. (#289) (#962)
- Le texte du volet de visualisation et de Quick Look peut être sélectionné à la souris (glisser, double-clic sur un mot, Shift+click) et copié avec Ctrl+C ou un clic droit : fichiers texte et de code, Markdown, et texte des documents Word et des diapositives. L’aperçu Markdown et Quick Look affichent aussi les images auxquelles un fichier fait référence par un chemin situé dans son propre dossier (`![](img/a.png)`, `<img src="a.png">`) ; les images web, les chemins qui pointent hors du dossier et les images manquantes ou trop volumineuses continuent d’afficher leur description. Le volet de visualisation affiche la taille d’un dossier sélectionné, avec tout son contenu, calculée en arrière-plan (« Calcul… » pendant ce temps) même lorsque « Calculer la taille des dossiers » est désactivé, et les détails situés dessous peuvent être repliés avec le bouton à côté d’« Infos », afin que l’aperçu occupe tout le volet ; Arke mémorise ce choix. (#273) (#554) (#180)
- La carte Général de la fenêtre Propriétés indique désormais les dimensions d’une image et la cible d’un lien symbolique ou d’une jonction, et les deux colonnes de cartes sont équilibrées pour que la plus courte ne laisse pas d’espace vide. Dans Propriétés, « Modifier… » à côté de « S’ouvre avec » permet désormais de choisir l’application par défaut pour ce type de fichier, comme dans l’Explorateur de fichiers, au lieu d’ouvrir le fichier. (#830)
- Quick Look lit désormais les fichiers audio comme les vidéos, avec une barre pour la lecture et la pause, la position et la durée, et sa fenêtre peut être redimensionnée en faisant glisser ses bords : Arke mémorise sa taille, et un double-clic sur un bord replace ce côté en mode automatique. Left et Right permettent désormais toujours de passer au fichier précédent et au fichier suivant dans tous les modes d’affichage, comme dans Windows Photos (Up et Down permettent toujours de se déplacer de ligne en ligne dans le mode Icônes), et l’indication en bas le précise ; le passage à un autre fichier avec les touches de direction communique ses détails (type, taille) aux lecteurs d’écran, comme à l’ouverture de Quick Look, et pas seulement son nom. Les éléments de la liste que Quick Look affiche pour un dossier sont cliquables : cela ferme Quick Look, ouvre ce dossier et sélectionne l’élément, comme le fait la liste du volet de visualisation. Quick Look est aussi une commande dans Paramètres > Raccourcis clavier, avec Space et Shift+Space comme touches par défaut ; effacez-les à cet endroit pour empêcher Space d’ouvrir Quick Look. (#546) (#795) (#508)
- Les fichiers RAW d’appareil photo (CR2, CR3, NEF, ARW, DNG, RAF, ORF, RW2 et autres) affichent l’aperçu qu’ils contiennent comme miniature, dans le volet de visualisation et dans Quick Look, avec l’appareil photo et l’exposition, sans aucun codec RAW installé (#333)
- La Corbeille fonctionne davantage comme un dossier : comme ailleurs, ses éléments affichent des miniatures et des icônes de fichier, peuvent être sélectionnés en traçant un rectangle de sélection depuis une zone vide, et peuvent être glissés vers un dossier (dans un onglet, la barre latérale ou le Bureau) ou coupés puis collés dans un dossier pour y être restaurés, comme dans l’Explorateur de fichiers. Elle répond aux mêmes touches qu’un dossier : Home, End, Page Up et Page Down permettent de parcourir ses éléments, Shift+Delete supprime définitivement (avec la même confirmation), son menu d’élément possède des touches d’accès (D pour Supprimer définitivement, aussi avec Shift), et dans sa boîte de confirmation, Left et Right permettent de passer d’un bouton à l’autre et Y ou N d’y répondre. La ligne de la Corbeille dans la barre latérale propose « Vider la Corbeille » et « Tout restaurer » dans son menu contextuel ; tous deux demandent d’abord confirmation, comme les boutons de la page. Le vidage juste après la suppression de fichiers patiente un instant pour les fichiers que le système retient encore au lieu de signaler « accès refusé », indique combien d’éléments ont été supprimés et combien n’ont pas pu l’être, et invite à réessayer dans un instant si l’un d’eux est encore utilisé. (#372) (#812) (#739) (#795) (#844) (#679) (#899)
- Le menu contextuel d’un résultat de recherche propose « Ouvrir l’emplacement du fichier » (dans cet onglet, avec l’élément sélectionné) et « Ouvrir l’emplacement du fichier dans un nouvel onglet » ; lorsque des résultats de plusieurs dossiers sont sélectionnés, la commande d’ouverture dans un nouvel onglet ouvre chaque dossier dans son propre onglet, jusqu’à 8 (#487) (#695)
- Paramètres › Apparence propose trois vignettes de thème (Clair, Sombre, Système) avec, en dessous, « Style sombre » pour choisir le thème sombre utilisé par Sombre et Système, une rangée d’échantillons ronds de couleur d’accentuation avec « Personnalisé » qui ouvre la bande de teintes et le code couleur, et une seule carte « Arrière-plan de la fenêtre » pour le matériau et la teinte. Les paramètres modifiés peuvent aussi être réinitialisés depuis leur menu contextuel, une page entière avec « Réinitialiser cette page », ou l’ensemble avec « Réinitialiser tout aux valeurs par défaut » dans Général, avec confirmation préalable et possibilité d’annulation ; les favoris, le menu contextuel, les raccourcis, les exclusions de recherche et le mode de fonctionnement d’Arke avec Windows (ouverture des dossiers, Win+E, menu Démarrer, démarrage à l’ouverture de session, exécution en arrière-plan) sont conservés.
- Paramètres compte désormais onze pages mieux organisées qui indiquent ce que vous avez modifié, avec un ↺ pour rétablir chaque élément.
- Une commande « Afficher ou masquer les extensions de noms de fichiers » est désormais disponible : elle se trouve dans la palette de commandes, ou vous pouvez lui attribuer un raccourci dans Paramètres > Raccourcis clavier (elle n’en a aucun par défaut). (#880)
- Un clic sur le nombre d’éléments dans la barre d’état affiche désormais la taille du dossier : d’abord celle des fichiers qu’il contient, puis le total avec ses sous-dossiers une fois celui-ci calculé en arrière-plan. Cliquez de nouveau dessus pour la masquer. (#775)
- Lorsque les onglets sont en haut, la barre d’onglets peut prendre place dans la barre de titre : les onglets, « + » et le bouton Espaces de travail partagent la ligne avec les boutons de la fenêtre, la recherche se déplace dans la zone de chemin (sa loupe ou Ctrl+F la transforme en zone de recherche), une liste « Tous les onglets » apparaît lorsque les onglets ne tiennent plus, et le bouton qui replace les onglets dans la barre latérale se trouve sur la ligne de titre. Les boutons Précédent, Suivant et Actualiser peuvent aussi se trouver au début de la barre de titre. À cet endroit, les onglets conservent leur largeur normale au lieu de rétrécir à côté d’un grand espace vide, et Paramètres, Accueil et la Corbeille placent leur zone de recherche à l’emplacement de la zone de chemin d’un onglet de dossier ; sinon, la zone de recherche des pages se trouve à l’emplacement de celle d’un onglet de dossier, avec la même largeur, si bien que changer d’onglet ne la déplace pas.
- La touche Up à la racine d’un lecteur (C:\) ouvre désormais Accueil avec le focus clavier sur ce lecteur, afin qu’un lecteur d’écran annonce où vous êtes arrivé, et le bouton Monter n’y est plus désactivé. Nouvelle commande « Atteindre Accueil » dans la palette de commandes, à laquelle vous pouvez attribuer un raccourci dans Paramètres › Raccourcis clavier. (#878)
- Le guide de configuration est désormais une page de bienvenue, le premier onglet au tout premier démarrage d’Arke, avec les options que la plupart des utilisateurs souhaitent déjà sélectionnées : un seul bouton « Commencer » applique l’ensemble (les habitudes de l’Explorateur de fichiers, l’apparence, vos dossiers d’Accès rapide comme favoris ; rien ne change dans Windows sauf si vous le choisissez) et l’onglet devient Accueil, tandis que « Personnaliser » affiche tous les choix sur la même page, désormais avec l’emplacement des onglets. Paramètres › À propos et mises à jour › Page de bienvenue permet de la rouvrir.
- La page Nouveautés commence désormais par les temps forts d’une version sous forme de cartes, chacune avec une image, et replie les autres nouvelles fonctionnalités et corrections en dessous, en indiquant leur nombre. Elle ne s’ouvre automatiquement qu’après une mise à jour qui apporte des temps forts (même si la version qui les contenait a été ignorée) ; après les autres mises à jour, une notification dans le coin indique qu’Arke a été mis à jour et permet de l’ouvrir.
- Les espaces de travail sont plus faciles à trouver : le menu contextuel d’un onglet et le menu de l’en-tête Onglets proposent « Enregistrer les onglets comme espace de travail… » et listent les espaces de travail enregistrés, que l’on peut ouvrir d’un clic. Un nouvel espace de travail est nommé d’après ses onglets (« Téléchargements + 2 ») au lieu d’« Espace de travail », et peut toujours être renommé ; un espace de travail enregistré peut désormais être mis à jour avec les onglets actuellement ouverts via « Mettre à jour avec les onglets actuels », à côté de Renommer et Supprimer sur sa ligne du panneau Espaces de travail, et la notification propose Annuler, mais les espaces de travail ne changent toujours jamais d’eux-mêmes. Un espace de travail enregistré mémorise aussi les dossiers qui étaient développés dans la liste Détails (« Développer les dossiers dans la liste ») et les développe de nouveau à son ouverture. (#445) (#760)

### Corrections

- Un fichier déplacé du Bureau vers un dossier dans Arke ne laisse plus son icône sur le Bureau, et les fenêtres de l’Explorateur de fichiers ainsi que le Bureau s’actualisent désormais immédiatement lorsqu’Arke déplace, copie, supprime, renomme ou crée lui-même des éléments (#831)
- Paramètres › À propos et mises à jour : « Nouveautés de cette version » et « Afficher les nouveautés après la mise à jour » se trouvent désormais juste sous la carte de mise à jour, et la description de cette dernière précise qu’elle ouvre un onglet uniquement pour les versions comportant des nouveautés ; le chemin de téléchargement, le fichier de paramètres et la désinstallation sont de simples lignes sous « Réseau et emplacements de fichiers », et la date de dernière vérification est écrite selon le format de date de la liste de fichiers dans votre langue. Dans Paramètres › Navigation, « Barre d’état sous la liste » est une ligne à part entière, et non plus une ligne sous « Afficher les cases à cocher ».
- La couleur d’accentuation « Windows » est désormais celle affichée par Paramètres Windows, et non un mélange plus sombre, et elle suit ses variations lorsque le fond d’écran change. (#958)
- Les touches Retour et Avancer du navigateur, ainsi que les gestes de retour et d’avancement des souris et logiciels de gestes, permettent désormais de reculer et d’avancer comme Alt+Left et Alt+Right (#472)
- Le collage depuis l’historique d’un gestionnaire de presse-papiers (comme Ditto ou CopyQ) fonctionne désormais dans Arke : l’élément est collé dans le champ de texte actif ou la liste de fichiers, au lieu de rester sans effet.
- Il est désormais possible de faire glisser un rectangle de sélection depuis un espace vide de la colonne active de la vue en colonnes pour sélectionner plusieurs éléments. (#797)
- Maintenir Ctrl enfoncé puis faire glisser l’un de plusieurs éléments sélectionnés les copie tous, comme dans l’Explorateur de fichiers, et pas seulement celui qui se trouve sous le pointeur.
- La copie de fichiers est désormais visible : les éléments copiés clignotent brièvement. Les éléments coupés restent aussi estompés dans la colonne de gauche de la vue en colonnes après l’ouverture d’un dossier à côté d’eux.
- « Extraire vers name\ » n’ajoute plus un second dossier lorsque l’archive ne contient déjà qu’un seul dossier : son contenu va directement dans « name\ ». Les ensembles RAR nommés selon la règle « dernier numéro + 1 » de WinRAR (comme `name.1.rar` et `name.2.rar`) sont désormais extraits avec tous leurs volumes et, sous Windows 10, l’extraction d’une archive RAR, 7z ou tar xz / bzip2 / zstd indique que Windows 10 ne prend pas en charge le format, au lieu de laisser entendre que le fichier est peut-être endommagé ; « Ouvrir avec l’application par défaut » à côté confie le fichier au programme que Windows lui associe. (#450) (#858)
- Un fichier dont Windows ouvre le type avec Arke (un .7z configuré pour s’ouvrir avec Arke) apparaît désormais sélectionné dans son dossier, avec une note, au lieu qu’Arke ouvre fenêtre sur fenêtre jusqu’au blocage ; et une demande qui fait sans cesse l’aller-retour entre Arke et l’Explorateur de fichiers en l’espace de quelques secondes reste sans suite.
- Un fichier récent dans Accueil propose désormais « Supprimer des fichiers récents » dans son menu contextuel, comme dans l’Explorateur de fichiers : le fichier est retiré immédiatement de la liste. (#696)
- Le mode Icônes centre désormais sa grille : l’espace à gauche de la première colonne d’icônes est égal à celui à droite de la dernière, au lieu d’environ 5 px à gauche et 30 px à droite. (#854)
- La fenêtre de candidats de la méthode de saisie s’affiche désormais sous la zone de recherche et la zone de nouvel onglet lorsqu’on commence à y saisir du texte alors qu’elles sont vides, au lieu d’apparaître dans un coin de l’écran. (#876)
- Bureau, Téléchargements, Documents, Images, Musique et Vidéos affichent désormais leurs propres icônes dans la liste de fichiers, même après leur déplacement vers un autre lecteur, au lieu de l’icône d’un dossier ordinaire. (#915)
- Les rapports de problèmes incluent désormais le journal antérieur au dernier redémarrage d’Arke et beaucoup plus de lignes récentes, afin que ce qui s’est passé quelques minutes plus tôt y figure toujours. Sur les anciennes versions de Windows 10, le journal n’ajoute plus une ligne d’erreur pour chaque fenêtre qui s’ouvre ou se ferme, et les lignes d’erreur de la couche de fenêtrage indiquent désormais de quel fichier elles proviennent.
- Une fenêtre agrandie lors de la dernière fermeture d’Arke s’ouvre désormais immédiatement agrandie, sans apparaître d’abord à la taille par défaut (#244)
- Lorsque « Sélectionner un élément lorsque le pointeur reste dessus » est activé, déplacer le pointeur sur un autre élément alors qu’un menu contextuel est ouvert ne modifie plus la sélection : la touche Suppr et les autres commandes du menu agissent donc sur l’élément visé par le clic droit. (#935)
- Dans le thème sombre, les menus et les listes déroulantes n’ont plus de bord noir ni d’ombre dure, mais une ombre douce comme les boîtes de dialogue ; lorsqu’une teinte d’arrière-plan est définie, les menus, listes déroulantes, info-bulles et boîtes de dialogue adoptent également cette teinte (#798)
- Les emplacements réseau ne sont plus répertoriés en double, et un emplacement supprimé ne réapparaît pas lorsque vous le visitez à nouveau, jusqu’à ce que vous le saisissiez dans la barre d’adresses. (#250)
- La saisie dans la barre d’adresses d’une page du Panneau de configuration sous la forme affichée par l’Explorateur de fichiers (par exemple `Control Panel\Hardware and Sound`), d’un dossier `shell:` ou d’un objet `::{CLSID}` l’ouvre désormais dans l’Explorateur de fichiers ; une page que Windows n’y répertorie pas affiche un message indiquant qu’elle est introuvable, et les dossiers continuent de s’ouvrir dans Arke (#504)
- La barre latérale ouverte par-dessus celle qui est réduite se ferme désormais lorsque le pointeur quitte la fenêtre, au lieu de rester ouverte. (#841)
- Une opération en attente dans la file affiche désormais sa position, par exemple « En file d’attente (2 sur 5) ». (#741)
- F2 renomme un favori, un lecteur ou un emplacement réseau dans la barre latérale, et un favori dans Accueil peut être renommé même lorsque la barre latérale est réduite et que la section Favoris est repliée. (#795)
- Lorsque « Afficher les extensions de noms de fichiers » est désactivé, le renommage d’un fichier n’affiche désormais que son nom sans extension, et l’extension est conservée, comme dans l’Explorateur de fichiers. Cliquer sur un autre élément pendant le renommage laisse la sélection sur l’élément cliqué ; auparavant, elle revenait à l’élément renommé. (#663) (#874)
- Dans le mode Détails et le mode Colonnes, faire glisser depuis l’espace vide d’une ligne non sélectionnée (après le nom, entre les colonnes, à côté de la taille) dessine désormais un rectangle de sélection, comme dans l’Explorateur de fichiers ; les éléments sélectionnés se déplacent ou se copient toujours en les faisant glisser depuis n’importe quel endroit de leur ligne, et tout élément peut l’être depuis son icône ou son texte. (#917) (#871) (#973)
- Cliquer dans un texte en persan, en arabe ou en hébreu dans le champ de renommage, la fenêtre Propriétés ou les champs de recherche et d’adresse place désormais le curseur à l’endroit cliqué, et celui-ci est dessiné à sa position réelle (#868)
- Les lecteurs d’écran lisent les noms de fichiers comme la liste les affiche : sans extension lorsque les extensions sont masquées. (#880)
- Si NVDA est déjà en cours d’exécution à l’ouverture d’une fenêtre d’Arke, il suit désormais la navigation au clavier dans cette fenêtre dès le départ et lit chaque élément à mesure que vous parcourez la liste de fichiers ou Quick Look. Auparavant, NVDA examinait parfois la fenêtre juste avant que la prise en charge des lecteurs d’écran d’Arke soit prête, puis restait silencieux pendant les déplacements au clavier.
- Faire glisser la zone de recherche déplace désormais réellement la fenêtre, comme le reste de la barre de titre ; dans 0.11, la fenêtre restait immobile.
- Cliquer dans la zone de recherche vide lance désormais la recherche avec l’étendue choisie dans Paramètres › Recherche, tout comme Ctrl+F ; le paramètre est renommé « Étendue de recherche par défaut ». (#896) (#833)
- La recherche dans les sous-dossiers et sur l’ensemble du PC ignore la casse comme l’Explorateur de fichiers : « Heronite » trouve désormais aussi heronite.zip
- Ctrl+Alt+Space ajoute l’élément sous le pointeur à la sélection ou l’en retire, comme Ctrl+Space : utilisez-le lorsque Ctrl+Space active et désactive la méthode de saisie chinoise. (#944)
- Les raccourcis (fichiers `.lnk` et `.url`) affichent désormais la petite flèche de raccourci sur leur icône, comme dans l’Explorateur de fichiers, à toutes les tailles d’icônes
- L’enregistrement d’un raccourci comme Ctrl+Shift+- affiche et annonce désormais les touches enfoncées au lieu du symbole obtenu avec Maj (Ctrl+_), et les raccourcis enregistrés précédemment s’affichent de la même façon (#883)
- Dans un onglet fractionné, le côté actif se distingue plus facilement : outre son liseré de couleur d’accentuation, son arrière-plan est légèrement teinté de la couleur d’accentuation
- Le pincement sur un pavé tactile de précision redimensionne désormais les icônes, comme Ctrl+molette. (#825)
- Un dossier que vous supprimez ou déplacez dans Arke disparaît désormais immédiatement de l’arborescence des dossiers de la barre latérale, et les dossiers que d’autres programmes créent ou suppriment dans le dossier que vous consultez apparaissent ou disparaissent également de l’affichage ; les autres dossiers de l’arborescence se mettent à jour lorsque vous les développez à nouveau. (#914)
- Les chiffres de l’interface ont désormais tous la même largeur : les noms et les nombres comme « 202611 » et « 202622 » s’alignent donc comme dans l’Explorateur de fichiers.
- La notification « Déplacé vers la Corbeille » (et les autres notifications) se ferme désormais toujours automatiquement après le délai habituel, même après plusieurs suppressions d’affilée ; elle ne se met en pause que lorsque le pointeur se trouve dessus. (#887)
- Lorsque les mises à jour automatiques sont activées, une mise à jour trouvée s’affiche désormais sous la forme d’une seule carte qui évolue sur place (« Version 0.12.0 trouvée, téléchargement en arrière-plan 43% », puis « Redémarrer maintenant »), au lieu d’afficher d’abord brièvement « disponible » avec des boutons. L’activation des mises à jour automatiques lance immédiatement une vérification ; une mise à jour téléchargée pendant qu’Arke fonctionne en arrière-plan sans fenêtre ouverte s’installe aussitôt, de sorte que la fenêtre suivante utilise la nouvelle version ; une version de test plus récente que la version stable indique quand elle basculera, et Paramètres indique quand Arke a effectué sa dernière vérification. La mise à jour d’Arke ne vous demande plus non plus de mettre à jour manuellement le service de recherche en arrière-plan à chaque fois ; Paramètres ne propose la mise à jour que si le service installé est trop ancien pour fonctionner avec cette version.
- Win+E continue d’ouvrir Arke pendant que celui-ci fonctionne en arrière-plan, sur les PC où Windows envoie directement Win+E à l’Explorateur de fichiers ; auparavant, le raccourci pouvait de nouveau ouvrir l’Explorateur de fichiers au bout d’un certain temps, jusqu’au redémarrage d’Arke (#34)

## 0.11.2 (2026-12-04)

### Corrections

- Dans la fenêtre Propriétés, Tab et Shift+Tab permettent de passer d’un contrôle à l’autre, Space coche ou décoche les cases Lecture seule et Caché, et les lecteurs d’écran les annoncent comme des cases à cocher avec leur état, y compris « partiel » (#795)
  
Lorsqu’une opération sur un fichier échoue alors que le focus est dans la liste des fichiers, par exemple lors de la suppression d’un fichier en cours d’utilisation, le focus se déplace vers le bouton Réessayer ou Fermer du message d’erreur et les lecteurs d’écran lisent le message ; Esc revient à la liste et F6 permet d’atteindre un message d’erreur affiché (#795)
- Les menus d’Accueil, de la barre latérale et des onglets ont désormais des clés d’accès, soulignées comme dans le menu de la liste des fichiers et annoncées par les lecteurs d’écran ; appuyer sur une lettre exécute la commande correspondante. Le bouton Ouvrir avec de Quick Look a lui aussi un raccourci, Ctrl+Shift+Enter, et les boutons indiquent leurs raccourcis. Dans le panneau Options d’affichage, Tab revient du dernier choix au premier (#795)
- Les lecteurs d’écran peuvent lire le raccourci clavier (comme Alt+Enter) et la clé d’accès de chaque élément de menu contextuel, comme dans les menus de l’Explorateur de fichiers (#795)
- Les menus des cartes d’Accueil, des onglets, des lignes de la barre latérale et de l’historique des commandes Précédent et Suivant prennent le focus clavier à leur ouverture : les touches fléchées, Home, End, Enter et Esc y fonctionnent, les lecteurs d’écran lisent chaque élément et le focus revient à son emplacement précédent à la fermeture du menu (#795)
- Les lecteurs d’écran lisent désormais Quick Look (avec le type et la taille de l’élément) lorsqu’il est ouvert, ainsi que la fenêtre Propriétés dès son ouverture, au lieu de rester silencieux (#795)
- Lecteurs d’écran et clavier : Enter sur un élément de la Corbeille ouvre son menu (Restaurer, Ouvrir l’emplacement d’origine, Supprimer définitivement) ; la page affichée lorsqu’un dossier ne peut pas être ouvert place le focus sur Réessayer ou Se connecter, Tab et les flèches permettant de passer d’un bouton à l’autre ; le bouton Se connecter ne fait plus relire le message par-dessus la boîte de dialogue de connexion ; l’échec d’une restauration ou d’une suppression définitive dans la Corbeille place le focus sur son message (#795)
- La commande « lire la barre d’état » de NVDA (NVDA+End) lit désormais le nombre d’éléments et la sélection du dossier actif (#795)
- Lorsqu’Arke est installé pour tous les utilisateurs et que « Ouvrir les dossiers dans Arke » est activé, les programmes exécutés en tant qu’administrateur (comme « Ouvrir l’emplacement du fichier » du Gestionnaire des tâches) ouvrent les dossiers dans Arke au lieu d’échouer avec l’erreur « Classe non enregistrée » ; Arke s’exécute toujours sous votre compte, et non en tant qu’administrateur (#451)
- Les programmes exécutés en tant qu’administrateur (comme « Ouvrir l’emplacement du fichier » du Gestionnaire des tâches) ouvrent désormais les dossiers dans Arke pour chaque copie d’Arke, et non plus seulement pour une installation pour tous les utilisateurs : l’activation de « Ouvrir les dossiers dans Arke » demande une fois une approbation d’administrateur, et Arke s’exécute toujours sous votre compte. En cas de refus, seuls ces programmes continuent d’utiliser l’Explorateur de fichiers, et Paramètres propose « Corriger » pour redemander ; la désactivation du paramètre supprime à nouveau cette inscription (#451, #629)
- Après « Graver avec l’Explorateur de fichiers » sur un disque vierge, les fenêtres que l’Explorateur de fichiers ouvre sur ce lecteur pendant la gravure restent dans l’Explorateur de fichiers au lieu d’être à nouveau ouvertes dans Arke (#470)
- Un dossier synchronisé par un fournisseur de cloud comme Synology Drive conserve son propre nom dans les favoris et sous Ce PC, au lieu d’afficher celui du fournisseur. (#801)
- La commande « Afficher dans le dossier » d’autres programmes n’échoue plus en permanence avec l’erreur « Classe non enregistrée » après le déplacement ou la suppression de l’installation d’Arke qu’ils utilisaient : lorsque « Ouvrir les dossiers dans Arke » est activé, Arke réécrit à chaque démarrage l’inscription qu’ils utilisent (#750, #793)
- Dans la boîte de dialogue « Certains noms sont déjà utilisés », le focus est initialement sur Continuer, Tab permet d’atteindre tous les boutons, y compris Conserver les deux, Remplacer et Ignorer pour chaque élément, et Enter et Space les activent, ce qui permet aux utilisateurs de lecteurs d’écran d’y répondre (#795)
- Accueil, la Corbeille et Paramètres, dans la barre latérale, s’ouvrent comme un dossier : Ctrl+click ouvre la page dans un nouvel onglet en arrière-plan, Ctrl+Shift+click ou Ctrl+middle click dans un nouvel onglet au premier plan, et Ctrl+click ne ferme plus une page Paramètres ouverte. (#591, #787)
- Tous les contrôles des boîtes de dialogue de lecteur réseau et d’Espaces de travail sont accessibles avec Tab : leurs zones de texte sont des arrêts de tabulation, Tab ne reste plus bloqué dans le nom de l’espace de travail et chaque ligne de choix (type de connexion, lettre de lecteur, méthode de connexion) ne constitue qu’un seul arrêt, et les touches fléchées permettent d’y sélectionner une option. La demande de confirmation de la Corbeille prend le focus clavier à son ouverture, de sorte qu’Enter, Esc et Tab y fonctionnent immédiatement (#795)
- En densité compacte, la barre d’utilisation du dernier lecteur sous Ce PC dans la barre latérale n’est plus tronquée. (#673)
- Les icônes de dossier personnalisées des favoris restent nettes dans la barre latérale lorsque la page Accueil ou Paramètres est ouverte. (#761)
- Il est à nouveau possible de saisir des espaces lors du renommage d’un favori dans la barre latérale (#807)
- Le filtrage d’un dossier dans la zone de recherche ne tient pas compte de la casse : la saisie de « Heronite » trouve désormais heronite#2.0.0.zip
- Les favoris de la page Accueil affichent l’icône personnalisée d’un dossier, comme dans la barre latérale
- La commande Renommer du menu d’un favori sur Accueil fonctionne aussi lorsque la barre latérale est réduite, et F2 sur un favori d’Accueil le renomme. La réduction de la barre latérale avec Ctrl+B alors que le focus s’y trouve le déplace vers le dossier au lieu de le perdre (#795)
- La saisie dans la zone de recherche d’Accueil ferme désormais les options de recherche situées en dessous, comme dans un dossier, au lieu de les laisser masquer les résultats
- Le focus clavier n’est plus perdu sur un élément vide, où Tab et les raccourcis cessent de fonctionner et où le lecteur d’écran se tait : Esc dans le menu d’une ligne de la barre latérale ramène à la ligne ; Précédent et Suivant entre un dossier et Accueil ou la Corbeille déplacent le focus vers ce qui est affiché ; un bouton qui devient gris pendant l’opération (Corriger, Continuer à l’invite d’administrateur) conserve le focus ; Arrêter et Débloquer dans la fenêtre Propriétés laissent le focus dans la fenêtre ; le retour à la première étape du guide de configuration place le focus sur le guide. Si autre chose le retire malgré tout, il passe à l’emplacement valide le plus proche. Lorsque la barre latérale est réduite, Tab sur Accueil et dans la Corbeille atteint aussi la zone de recherche de la page (#795)
- Les boutons situés en bas du menu contextuel (Couper, Copier, Renommer, Supprimer) sont accessibles avec les touches fléchées et lus par les lecteurs d’écran : Down depuis le dernier élément y accède, Left et Right permettent de passer de l’un à l’autre et Enter active celui qui a le focus. Up depuis le premier élément mène toujours à « Plus d’options » (#795)
- Un clic droit en dehors d’un menu ouvert, y compris juste à côté de son bord, le ferme désormais et ouvre le menu de l’élément situé sous le pointeur, comme dans l’Explorateur de fichiers (#600)
- Lorsqu’un menu contextuel met plus de 5 secondes à être lu, le journal indique désormais à quelle étape il est bloqué et quelles extensions sont concernées. Un type d’élément dont le menu a été abandonné n’est plus lu à l’avance, afin qu’une extension bloquée ne retarde pas aussi le menu suivant (#726)
- Les menus d’Accueil, de la barre latérale et des onglets restent ouverts lorsque Ctrl, Shift ou Alt est pressé seul, comme le menu de la liste des fichiers, de sorte qu’appuyer sur Ctrl pour faire taire un lecteur d’écran ne les ferme plus (#795)
- F6 sur Accueil et dans la Corbeille ne parcourt que ce que la page affiche, au lieu de laisser le focus clavier sur l’affichage masqué des dossiers, et les lecteurs d’écran lisent le dossier sur lequel les touches fléchées placent le focus dans les suggestions de la barre de chemin d’accès (#795)
- Dans la fenêtre Propriétés, le focus clavier reste sur la ligne SHA-256 pendant que Calculer devient Annuler puis Copier, et Tab continue de fonctionner après la disparition d’un bouton comme Débloquer (#795)
- Lorsque la barre latérale est réduite, les favoris affichent l’icône personnalisée de leur dossier, comme dans la barre latérale complète (#808)
- Dans la Corbeille, la touche Menu, Shift+Menu et Shift+F10 ouvrent le menu de l’élément qui a le focus clavier ; les touches fléchées, Enter et Esc fonctionnent dans ce menu, que les lecteurs d’écran lisent désormais (#795)
- Un clic droit n’importe où dans une zone de texte (recherche, renommage, barre d’adresse) conserve le texte sélectionné, de sorte que Couper et Copier dans le menu agissent sur celui-ci, comme dans l’Explorateur de fichiers (#693)
- Faire glisser des fichiers avec le bouton droit dans Arke ou vers l’Explorateur de fichiers affiche, au relâchement, le menu permettant de choisir copier, déplacer ou créer un raccourci, y compris dans le dossier qui les contient et dans un dossier d’un autre onglet (#667)
- Le texte arabe ou hébreu sélectionné dans les zones de recherche, de renommage et d’adresse est désormais entièrement mis en surbrillance, y compris avec Sélectionner tout (#692)
- Lorsque l’emplacement de recherche de la zone de recherche est Sous-dossiers ou Ce PC, la zone vide ne remplace plus la liste par des résultats de recherche vides : la liste conserve les fichiers du dossier jusqu’à ce que vous saisissiez du texte, comme dans l’Explorateur de fichiers, de sorte que Tab passe de la zone aux fichiers (#795)
- Tab dans la zone de recherche passe directement à la liste des fichiers, comme dans l’Explorateur de fichiers, au lieu de s’arrêter dans les options de recherche situées en dessous. Alt+Down, ou Enter dans la zone vide, les ouvre (#795)
- Shift avec la touche Menu ouvre le menu contextuel avec les commandes supplémentaires que Windows n’affiche qu’avec Shift, comme Shift+right-click (#795)
- Shift+F10 et la touche Menu ouvrent le menu de la ligne de la barre latérale qui a le focus clavier, le même menu que celui ouvert par un clic droit (#795)
- Le survol du bouton Agrandir affiche les dispositions d’ancrage de Windows 11 et un double-clic sur la barre de titre agrandit ou restaure la fenêtre du premier coup, même juste après l’arrivée du pointeur dessus
- Dans un onglet fractionné, un côté en mode Colonnes n’affiche plus de volet de visualisation vide à côté de sa propre colonne de visualisation (#806)
- L’annulation du fractionnement d’un onglet conserve le côté actif et ferme l’autre, au lieu de le transformer en nouvel onglet : les onglets ne s’accumulent plus au fil des fractionnements et de leurs annulations. Ctrl+Shift+T rouvre le côté fermé sous forme d’onglet. (#796)
- Quick Look lit les vidéos au format large et en haute résolution (comme un film en 3840x1608) en remplissant la fenêtre, au lieu de les afficher petites au centre avec du noir tout autour
- Faire glisser un bord de la fenêtre la redimensionne toujours ; un appui sur le bord n’est plus transmis à ce qui se trouve sous le pointeur (#658)
- Dans un dossier WSL, les suppressions (y compris avec Shift+Delete), déplacements, renommages et créations d’éléments dans Arke sont désormais visibles immédiatement dans la liste, sans actualisation manuelle. (#804)

## 0.11.1 (2026-12-03)

### Corrections

- Lorsque « Ouvrir les dossiers dans Arke » est activé, un serveur seul comme `\\192.168.1.5` saisi dans Win+R s’ouvre dans Arke et affiche ses partages, au lieu d’ouvrir l’Explorateur de fichiers (#676)
- En mode Icônes, les cases à cocher des éléments sont dessinées par-dessus les miniatures au lieu d’être masquées dessous (#746)
- En mode Colonnes, les éléments de la colonne parente peuvent être glissés comme n’importe quel autre élément, et la colonne défile lorsqu’un glisser s’approche de son bord supérieur ou inférieur (#525)
- Les boîtes de dialogue de confirmation fonctionnent désormais au clavier comme celles de l’Explorateur de fichiers : elles s’ouvrent avec le focus sur le bouton de confirmation, Left, Right et Tab permettent de passer d’un bouton à l’autre avec un contour de focus visible, et Space ou Enter activent le bouton qui a le focus ; passer à Annuler et appuyer sur Space ne lance donc plus la suppression (#564)
- Faire glisser des fichiers sans maintenir de touche enfoncée les déplace sur le même lecteur et les copie vers un autre, comme dans l’Explorateur de fichiers ; un paramètre permet de toujours les copier
- Les barres d’utilisation des lecteurs dans Accueil et la barre latérale sont de nouveau de la couleur d’accentuation : un changement de couleur d’accentuation apparaît donc immédiatement dans Accueil ; un lecteur presque plein passe toujours au rouge (#716)
- Le menu affiché après un glisser du bouton droit répertorie les commandes ajoutées par d’autres programmes pour le dossier cible, comme « Extraire ici » de 7-Zip (#719)
- Les fichiers déposés sur un programme (.exe, .bat ou .cmd, ou un raccourci) s’ouvrent avec celui-ci, comme dans l’Explorateur de fichiers (#458)
- Lorsque l’opération se poursuit en tant qu’administrateur, les mêmes noms déjà utilisés ne font plus l’objet d’une nouvelle demande : vos choix précédents, comme Remplacer, sont conservés tant que les fichiers restent inchangés (#586)
- Les éléments refusés faute d’autorisation (dans Program Files, par exemple) font désormais l’objet d’une demande sur la carte de l’opération elle-même : Continuer demande l’autorisation d’administrateur et mène leur traitement à bien, Ignorer les laisse tels quels. Pour un renommage ou un nouveau dossier, la demande apparaît dans une boîte de dialogue. Répondre non à l’invite du système ne change rien, et Arke refait la demande. (#586)
- Les dossiers glissés vers Favoris depuis un autre programme sont vérifiés au moment du dépôt : un dossier temporaire, comme celui extrait de 7-Zip par glisser, n’est donc plus épinglé
- Un favori glissé hors de la barre latérale et déposé sur un dossier reste dans Favoris au lieu d’être supprimé
- Lors d’un retour en arrière ou d’une remontée d’un niveau, le dossier d’où vous venez reste sélectionné et visible lorsque l’affichage de la taille des dossiers est activé et que la liste est triée par taille (#161)
- Un dossier collé sur un lien vers un dossier du même nom (jonction ou lien symbolique) est fusionné avec celui-ci ; seuls les fichiers de même nom qu’il contient font l’objet d’une demande, au lieu de proposer uniquement Conserver les deux ou Ignorer (#713)
- Un onglet suit désormais son dossier lorsque celui-ci, ou l’un de ses parents, est renommé dans Propriétés ou dans l’Explorateur de fichiers, au lieu de rester sur l’ancien chemin avec l’erreur « chemin introuvable » (#690)
- Un fichier situé sur un partage dont le chemin dépasse 260 caractères s’ouvre avec son type réel, et « Ouvrir avec » affiche sa véritable extension, comme dans l’Explorateur de fichiers (#712)
- Avec des écrans utilisant des échelles d’affichage différentes, Propriétés s’ouvre sur l’écran de la fenêtre à partir de laquelle elle a été ouverte, à sa taille habituelle, et une fenêtre restaurée sur un autre écran conserve sa taille enregistrée (#466)
- « Plus d’options » s’ouvre plus rapidement et n’échoue plus lorsque vous faites un nouveau clic droit pendant son chargement : un nouveau menu ne reste plus bloqué derrière un menu déjà fermé, le processus de menu en attente est préparé à l’avance selon les types d’éléments sur lesquels vous cliquez avec le bouton droit, et les sous-menus longs à remplir, comme « Ouvrir avec », se remplissent juste après le reste au lieu de retarder l’ensemble (#726)
- Les raccourcis réseau de l’Explorateur de fichiers s’affichent dans la barre latérale, et un raccourci de dossier ouvre sa cible au lieu d’un dossier contenant target.lnk (#744)
- Les documents Word, Excel et PowerPoint affichent une miniature dans les modes d’affichage Icônes lorsque Windows en possède une pour eux (l’image incorporée au document ou celle créée par la suite bureautique installée), comme dans l’Explorateur de fichiers
- L’ouverture de plusieurs fichiers sélectionnés (Ouvrir dans le menu, ou Enter) les transmet en une seule fois à leur programme, comme le fait l’Explorateur de fichiers : trois vidéos s’ouvrent ainsi comme une seule liste de lecture dans une seule fenêtre du lecteur, au lieu de trois fenêtres (#747)
- L’ouverture d’un dossier ou d’un fichier juste après son renommage, par exemple en appuyant sur Enter juste après avoir nommé un nouveau dossier, l’ouvre sous son nouveau nom au lieu d’échouer parfois avec « chemin introuvable »
- La fenêtre Propriétés suit la mise à l’échelle de l’interface
- « Rouvrir l’onglet fermé » figure toujours dans le menu d’un onglet, grisée lorsqu’aucun onglet n’a été fermé, et apparaît aussi dans le menu de la fenêtre ouvert depuis la zone vide de la barre de titre (#668)
- Le glisser de fichiers avec le bouton droit depuis un autre programme, comme l’Explorateur de fichiers, vers Arke affiche au relâchement le menu permettant de choisir entre copier, déplacer ou créer un raccourci (#667)
- La touche « Rechercher sur ce PC », lorsqu’aucune fenêtre n’est ouverte, place le curseur dans la zone de recherche même lorsque les nouvelles fenêtres s’ouvrent sur Accueil, au lieu qu’Accueil s’ouvre par-dessus la recherche (#708)
- Le passage d’une version à l’autre, par exemple entre la version finale et une version candidate, ne réinitialise plus vos paramètres, et les paramètres que cette version ne connaît pas sont conservés
- Les icônes des programmes, raccourcis et fichiers d’icônes sont nettes en mode Icônes, également sur les écrans mis à l’échelle (#748)
- La recherche dans les raccourcis clavier trouve une commande à partir de n’importe quelle touche du raccourci, comme Onglet suivant avec Ctrl+PageDown, et pas seulement à partir de la première
- « Afficher dans le dossier » depuis un autre programme fait désormais passer au premier plan une fenêtre Arke réduite lorsque le dossier est déjà ouvert (#669)
- Accueil en haut de la barre latérale et Paramètres en bas s’alignent sur les titres de section et les onglets, au lieu d’être décalés de 4 pixels vers la gauche (#686)
- Les enregistrements vidéo `.ts` (flux de transport MPEG) sont traités comme des vidéos : une image leur sert de miniature, dans le volet de visualisation et dans Propriétés, et ils se lisent dans Quick Look. Les fichiers TypeScript portant la même extension restent affichés comme du code
- Le paramètre de mise à jour automatique indique désormais qu’Arke vérifie les mises à jour environ une fois par heure, comme c’est le cas, et non une fois par jour
- Les lecteurs d’écran annoncent l’état des mises à jour dans Paramètres › À propos, comme « Arke est à jour », avec le nom de la carte Mises à jour, à chaque changement, et Tab s’arrête désormais sur la carte (#322)
- La suppression d’un espace de travail enregistré peut être annulée depuis la notification qui apparaît
- Arke n’exécute plus `wsl.exe` pour lister les distributions WSL dans le volet latéral, une opération que certains antivirus signalaient et qui pouvait prendre plusieurs secondes ; il les lit désormais dans le Registre (#734)

## 0.11.0 (2026-12-01)

### Nouvelles fonctionnalités

- L’acrylique est un nouveau matériau d’arrière-plan sous Windows 11 : le volet latéral et la barre supérieure laissent apparaître le Bureau et les fenêtres situées derrière, floutés. Sélectionnez-le dans Paramètres › Apparence › Matériau d’arrière-plan
- Les fichiers musicaux affichent la pochette qu’ils contiennent comme miniature et dans l’aperçu ; les morceaux sans pochette conservent leur icône (#449)
- Lors de l’enregistrement d’un raccourci dans Paramètres, Retour arrière l’efface désormais, ce qui permet de laisser une commande sans touche assignée ; Réinitialiser restaure la valeur par défaut (#604)
- La copie ou le déplacement vers des noms déjà utilisés ouvre désormais la boîte de dialogue d’Arke au lieu de celle de Windows : chaque élément est listé avec les deux tailles et les deux dates (la plus récente étant signalée), chacun avec ses propres options Conserver les deux, Remplacer ou Ignorer, ainsi que des boutons pour tous. Les dossiers de même nom sont fusionnés et les fichiers qu’ils contiennent font également l’objet d’une demande ; aucun élément apparu entre-temps n’est jamais remplacé
- Lorsqu’une copie, un déplacement, une suppression, un renommage ou la création d’un dossier nécessite des droits d’administrateur (dans Program Files ou à la racine de C:, par exemple), la notification et le centre des opérations proposent « Continuer en tant qu’administrateur » : Windows demande l’autorisation et Arke s’occupe du reste, avec sa propre indication de progression et un bouton Annuler, en demandant d’abord quoi faire des noms déjà utilisés (#586, #575)
- Ctrl+clic central ouvre un dossier dans un nouvel onglet et bascule vers celui-ci (#591)
- Les dossiers dotés d’une icône personnalisée dans l’Explorateur de fichiers (via leur desktop.ini) l’affichent aussi dans Arke, nette à toutes les tailles : en grandes icônes, une icône de 256 px remplit la vignette comme une pochette. Les vignettes des favoris du volet latéral l’affichent également (#274)
- Paramètres › Recherche définit la portée de Ctrl+F : ce dossier, ses sous-dossiers ou ce PC (#513)
- Les fichiers Photoshop (PSD, PSB) et Illustrator (AI) affichent la miniature qui y est enregistrée, dans l’affichage en icônes et l’aperçu, sans qu’aucun module complémentaire de miniatures soit installé ; un fichier enregistré sans miniature conserve son icône (#365)
- Les propriétés d’un lecteur entier calculent immédiatement son espace à partir de l’index de recherche lorsque « Rechercher sur ce PC » suit le lecteur avec le service de recherche : les dossiers de build ignorés par l’index sont comptabilisés pendant sa construction et n’ont donc plus besoin d’être parcourus ; un dossier modifié depuis n’est parcouru qu’une fois
- Une touche pour ramener Arke au premier plan depuis n’importe quel programme et placer le curseur dans « Rechercher sur ce PC » : à définir dans Paramètres › Raccourcis clavier, aucune n’est définie par défaut (#293)
- L’aperçu affiche la résolution, la durée et le débit binaire d’une vidéo, ainsi que la durée et le débit binaire d’un fichier musical, comme les détails de l’Explorateur de fichiers ; Quick Look affiche la résolution et la durée à côté de la taille (#574)
- Les boutons situés à côté de la barre d’adresse dépendent désormais uniquement de la largeur de la fenêtre, et non de la profondeur du dossier : la barre d’adresse conserve sa place dans la ligne et un chemin trop long est réduit à « … » (cliquez sur la zone vide à l’extrémité de la barre pour tout afficher) (#528)
- Les noms chinois peuvent être trouvés par leur pinyin, complet ou par initiales : saisir baogao ou bg trouve 报告.docx et 報告.docx, en chinois simplifié et traditionnel, lors du filtrage d’un dossier, de la recherche dans les sous-dossiers et de la recherche sur ce PC (#217)
- Mode portable : placez un fichier nommé `portable` ou un dossier `data` à côté d’arke.exe et Arke y conserve ses paramètres, son index, son journal et ses miniatures, et n’écrit rien d’autre dans Windows (#345)
- La Corbeille comporte une zone de recherche dans sa barre de titre : Ctrl+F filtre son contenu par nom ou par dossier d’origine de l’élément supprimé (#559)
- L’arabe, l’hébreu, le persan et les autres textes écrits de droite à gauche s’affichent dans le bon ordre dans les noms de fichiers, la barre d’adresse, les aperçus et partout ailleurs, au lieu d’être inversés ; les noms longs passent sur deux lignes dans l’affichage en icônes, dans l’ordre de lecture, et un nom raccourci se termine par ses points de suspension à gauche, là où la lecture s’arrête (#277)
- Faire glisser la zone de recherche déplace la fenêtre, comme le reste de la barre de titre
- La zone de recherche affiche désormais les filtres définis (type, taille, date) sous forme de jetons avant votre texte, avec la portée à sa droite ; la pastille bleue de la barre d’outils du dossier a donc disparu. Retour arrière au début de la zone supprime le dernier jeton et, lorsque la zone est étroite, ils sont représentés par un compteur
- Le nombre d’éléments et les informations sur la sélection (nombre et taille) s’affichent désormais dans une fine barre d’état sous la liste, laissant ainsi plus de place au chemin dans la ligne supérieure ; Paramètres › Fichiers et dossiers permet de la masquer (#528)
- Lorsque « Rechercher sur ce PC » est activé, la recherche dans les sous-dossiers d’un dossier d’un lecteur local, contenu des fichiers compris, tire ses résultats de son index au lieu de parcourir chaque dossier : les résultats d’un dossier volumineux arrivent donc beaucoup plus vite et les fichiers cloud disponibles uniquement en ligne ne sont toujours jamais téléchargés ; les dossiers ignorés par l’index restent tout de même explorés et les résultats de « Rechercher sur ce PC » affichent les mêmes attributs que le contenu d’un dossier (#563)
- Quick Look lit les vidéos : la lecture démarre avec le son, avec lecture et pause (K), navigation (← et → par bonds de 5 secondes, ou avec la barre), volume et plein écran (F ou un double-clic ; Esc permet d’en sortir). Les commandes se superposent à l’image et s’effacent pendant la lecture. Les vidéos sont décodées par la carte graphique dans un processus distinct, de sorte qu’un codec qui plante ou se bloque ne peut jamais entraîner Arke dans son plantage ; une vidéo qui ne peut pas y être lue affiche sa première image et le bouton Ouvrir, comme auparavant (#37)
- Les miniatures des vidéos dans l’affichage en icônes portent un petit symbole de lecture, ce qui permet de les distinguer facilement des photos (#481)

### Corrections

- Lecteurs d’écran : les lecteurs, dossiers et éléments récents de l’Accueil sont désormais annoncés comme des boutons, et non des liens (#322) Les listes déroulantes changent de valeur avec Up, Down, Home et End lorsqu’elles sont fermées, comme une zone de liste déroulante Windows ; Alt+Down ou F4 ouvre la liste (#322) Tab parcourt le volet de recherche et les boutons de la rangée de volets à raison d’un arrêt chacun ; les touches fléchées permettent de se déplacer à l’intérieur (#322)
- Faire glisser des fichiers hors de Bandizip lorsque son glisser-déposer rapide est activé les extrait dans le dossier sur lequel ils sont déposés, comme dans l’Explorateur de fichiers (#553)
- L’ouverture d’un lecteur contenant un disque vierge indique désormais que le disque est vierge et propose de le graver avec l’Explorateur de fichiers, au lieu d’attendre de nombreuses secondes pour ne rien afficher (#470)
- La recherche d’une seule lettre sur ce PC est encore plus rapide : une requête correspondant à presque tous les noms ne passe plus d’abord par la liste des noms distincts
- Les dossiers cloud dont le programme de synchronisation n’ajoute les fichiers disponibles uniquement en ligne qu’une fois le dossier affiché dans une fenêtre se remplissent de façon plus fiable à l’ouverture, et F5 y redemande les fichiers au programme de synchronisation (#319)
- Le bouton Aperçu active et désactive désormais aussi la colonne d’aperçu de l’affichage en colonnes ; sa désactivation ne laisse que les colonnes du dossier parent et du dossier actuel (#649)
- Dans la boîte de dialogue de suppression définitive, Y confirme et N annule, comme dans l’Explorateur de fichiers (#603)
- Paramètres › Menu contextuel nomme chaque entrée comme le menu lui-même, dans toutes les langues (#655)
- La copie ou le déplacement vers un lecteur qui ne peut pas conserver certaines propriétés d’un fichier (un lecteur USB exFAT) n’échoue plus : Arke demande, comme l’Explorateur de fichiers, s’il faut copier ces éléments sans ces propriétés ou les ignorer (#613)
- Ctrl+D déplace les éléments sélectionnés vers la Corbeille, comme dans l’Explorateur de fichiers
- Lorsque la suppression échoue pour de nombreux éléments, le message indique désormais le nombre d’échecs, la raison la plus fréquente et les noms qui vous sont familiers, au lieu d’une longue suite de noms de fichiers hachés (#575)
- Le bouton de confirmation de la boîte de dialogue semble enfoncé tant que la barre d’espace est maintenue dessus (#564)
- Un lecteur de CD ou de DVD, ou une image de disque montée, ne propose plus Formater ni Nettoyage de disque dans son menu, comme dans l’Explorateur de fichiers
- Les fichiers maintenus au-dessus de la barre d’adresse, de Précédent ou d’un dossier du volet latéral jusqu’à son ouverture peuvent être déposés sur la zone vide du dossier ainsi ouvert ; auparavant, le dépôt ne faisait rien (#596)
- La commande Éjecter d’un lecteur de CD, de DVD ou optique virtuel éjecte désormais le disque ou l’image, comme dans l’Explorateur de fichiers, au lieu d’échouer avec le message « est en cours d’utilisation » (#637, #643)
- Les fichiers glissés depuis le Bureau ou un autre programme tiennent désormais compte des touches maintenues, comme dans l’Explorateur de fichiers : Shift déplace, Ctrl copie, Ctrl+Shift crée des raccourcis et le curseur indique l’action correspondante (#609, #639)
- Lorsqu’une opération échoue sur de nombreux éléments, le message d’erreur et le centre des opérations peuvent afficher la liste complète des éléments en échec, avec la raison de chaque échec (#575)
- La Corbeille rapide ne se désactive plus d’elle-même jusqu’au redémarrage d’Arke lorsque la première suppression est effectuée dans une Corbeille vide : cette suppression passe par Windows et la suivante est de nouveau rapide
- Le titre Favoris de la barre latérale se trouve désormais au-dessus des vignettes de favoris, qui ne semblent donc plus faire partie d’Accueil ; la réduction de Favoris masque également les vignettes (#648)
- L’ouverture d’un dossier avec des barres obliques, comme `arke /e/notes` depuis Git Bash, ouvre désormais ce dossier dans Arke plutôt que d’afficher l’emplacement par défaut de l’Explorateur de fichiers (#550)
- L’étagère peut être masquée dans la barre latérale comme les autres sections : clic droit sur sa ligne › Masquer, puis clic droit dans une zone vide de la barre latérale pour la réafficher. Son contenu est conservé
- Accueil n’affiche plus son bloc « Emplacements réseau » lorsque la section Réseau est masquée dans la barre latérale (#584)
- Accueil dispose aussi de la barre de chemin : appuyez sur Ctrl+L ou cliquez dessus, saisissez ou collez un chemin et appuyez sur Enter pour y accéder dans le même onglet ; Esc ramène à Accueil (#479)
- Cliquer sur Accueil dans la barre latérale lorsqu’un onglet Accueil est affiché ne ferme plus cet onglet : « + » continue donc d’ajouter des onglets à la fin (#581)
- Accueil dispose aussi d’une zone de recherche : Ctrl+F y lance une recherche dans Ce PC, dans le même onglet, au lieu de passer au dossier situé sous Accueil (#559)
- Les barres d’utilisation des lecteurs sur Accueil sont grises comme celles de la barre latérale et ne deviennent rouges que lorsqu’un lecteur est presque plein
- Dans les langues aux libellés longs comme l’espagnol, les libellés du volet Informations ne chevauchent plus leurs valeurs (#597)
- La catégorie des favoris de la liste de raccourcis de la barre des tâches s’appelle désormais Favoris et ne porte donc plus le même nom que la catégorie Épinglé de Windows (#551)
- Le collage de milliers de fichiers lorsque de nombreux noms sont déjà pris ne pose la question qu’une fois et s’exécute jusqu’au bout ; une question posée pendant une copie dans un onglet en arrière-plan ramène cet onglet au premier plan au lieu de rester invisible (#642)
- Les nouvelles fenêtres après la première s’ouvrent désormais centrées, à la taille de fenêtre mémorisée, au lieu de la taille par défaut (#583)
- Paramètres › À propos › Licences répertorie aussi les ressources tierces qui ne sont pas du code, comme les données Unicode CLDR lues par la recherche pinyin
- Chemins longs : un nom de 255 caractères maximum peut être saisi ou collé (un collage plus long est tronqué pour respecter cette limite, comme dans l’Explorateur de fichiers), et les éléments dont le chemin dépasse 260 caractères, sur un lecteur ou un partage réseau, sont renommés, rétablis par Annuler, copiés et ouverts avec leurs noms et extensions réels ; un dossier à cette profondeur s’actualise aussi de lui-même lorsque son contenu change (#645)
- Un clic droit sur le bord d’un menu ouvert ne le ferme plus (#600)
- Un menu contextuel qui s’ouvre avec le pointeur sur « Plus d’options » n’ouvre plus ce dernier de lui-même ; celui-ci s’ouvre une fois le pointeur déplacé (#601)
- Un clic molette sur Paramètres, la Corbeille ou Accueil l’ouvre dans un nouvel onglet derrière l’onglet actif (#599)
- Un nouvel onglet ne fait plus apparaître brièvement une barre latérale et une page Accueil vides à son ouverture (#588)
- Les nouveaux onglets s’ouvrent comme dans un navigateur : un nouvel onglet, Ctrl+T et les onglets de la barre latérale vont à la fin, et les dossiers ouverts dans de nouveaux onglets depuis le contenu d’un onglet se placent juste après celui-ci, dans l’ordre où vous les avez ouverts (#656)
- La carte de glisser-déposer ne reste plus à l’écran après le dépôt d’un dossier à un endroit sans effet, par exemple sur lui-même (#578)
- Un dossier OneDrive affiche désormais les flèches de synchronisation pendant qu’un fichier qu’il contient est encore en cours de téléversement, au lieu d’une coche verte (#619)
- Les cartes de lecteur affichent l’espace libre et la barre d’utilisation d’un disque dans un lecteur optique, et un lecteur vide est toujours répertorié immédiatement (#647)
- « Ouvrir dans Terminal » et « Dupliquer l’onglet » sont dans la palette de commandes : Paramètres › Raccourcis clavier peut donc leur attribuer une touche (#632)
- Une longue liste de dossiers sous une flèche de la barre de chemin dispose désormais d’une barre de défilement (#558)
- La barre de chemin est désormais toujours dessinée comme un champ, à l’image de la zone de recherche, afin de se distinguer des boutons voisins (#646)
- Ctrl+W ferme la fenêtre Propriétés, comme Esc (#566)
- La boîte de dialogue de suppression définitive ouverte pendant un renommage reçoit désormais elle-même les touches Space et Enter, au lieu que Space ouvre Quick Look (#565)
- Dans la boîte de dialogue de suppression définitive, Space confirme désormais à son relâchement, comme un bouton dans Windows (#564)
- Une Corbeille volumineuse ne reste plus sur « Chargement » : les premiers éléments s’affichent immédiatement et les autres suivent au fur et à mesure de leur lecture (#660)
- L’actualisation (F5 ou le bouton d’actualisation) montre désormais qu’elle a eu lieu : la liste réapparaît en fondu une fois le dossier relu, comme le bref flash de l’Explorateur de fichiers ; lorsque les animations sont désactivées, le bouton d’actualisation s’illumine un instant à la place (#612)
- Ctrl+Shift+T restaure un onglet Accueil, Paramètres ou Corbeille fermé avec la page correspondante, et un clic molette sur Accueil l’ouvre dans un nouvel onglet, comme c’est le cas pour Paramètres (#599, #657, #660)
- Lorsqu’il continue de s’exécuter dans la zone de notification après la fermeture de la dernière fenêtre, Arke libère la mémoire graphique et les threads de miniatures inactifs laissés par cette fenêtre, ce qui réduit sa consommation de mémoire tant qu’aucune fenêtre n’est ouverte (#658)
- Les onglets Paramètres et Corbeille reviennent à leur place lors de la restauration des derniers onglets (#598)
- Dans les résultats de recherche, la colonne Emplacement peut être redimensionnée en faisant glisser son bord, un emplacement long conserve le début et la fin de son chemin, et une colonne Date de modification étroite tronque la date au lieu d’empiéter sur la colonne suivante (#624, #625, #626)
- Lorsque des résultats de recherche s’affichent dans un onglet, l’onglet, le titre de la fenêtre et la barre d’adresse affichent désormais « Résultats de la recherche dans … » au lieu de continuer à afficher le nom du dossier (#562)
- Dans l’affichage à deux volets, le séparateur peut désormais être déplacé en le faisant glisser depuis son bord droit, au lieu de démarrer une zone de sélection dans le volet droit (#567)
- En affichage partagé, la colonne Type s’affiche désormais dans les volets assez larges pour elle au lieu d’être toujours omise
- Les dossiers ouverts depuis le menu Démarrer (Documents, Téléchargements, etc.) placent désormais Arke au premier plan au lieu de faire seulement clignoter son bouton dans la barre des tâches (#573)
- Les onglets du bandeau supérieur affichent le chemin complet du dossier au survol, comme les onglets de la barre latérale (#577)
- Arke épinglé à la barre des tâches depuis l’une de ses fenêtres ouvre une fenêtre au clic ; lorsque Arke restait en arrière-plan, l’épingle le lançait en arrière-plan et rien ne s’affichait. Les épingles créées auparavant, y compris celle-ci, sont mises à jour une fois et continuent de partager le bouton des fenêtres d’Arke (#589)
- Les miniatures déjà vues réapparaissent plus vite : le cache disque les conserve dans quelques fichiers volumineux au lieu de dizaines de milliers de petits fichiers, que les antivirus ne contrôlent plus un par un. L’ancien dossier de cache est supprimé une fois, si bien que les miniatures sont recréées à mesure de l’ouverture des dossiers
- Sur un écran tactile, faire glisser un doigt fait désormais défiler la liste de fichiers, qui continue sur sa lancée après un geste rapide, au lieu de tracer un rectangle de sélection ; pour déplacer des fichiers, maintenez l’appui avant de faire glisser, comme dans l’Explorateur de fichiers (#378)
- La saisie dans la liste de fichiers permet désormais aussi d’atteindre les noms chinois par leur pinyin : `wd` ou `wendang` sélectionne 文档 (#659)
- Les boutons, les libellés de touches et les zones de texte ont partout la même apparence et réagissent de la même façon : un jeu unique de styles de boutons avec un état enfoncé et l’anneau de focus au clavier, les touches affichées sous forme de libellés de touches dans les options d’affichage, la palette et Quick Look, et une apparence unique pour les zones de texte
- Contrôles plus soignés : les commandes Copier ici, Déplacer ici et Effacer de l’étagère sont de véritables boutons avec icônes, les touches de raccourci s’affichent comme de simples libellés de touches, les lignes du menu contextuel se réorganisent aussi fluidement que les favoris, le champ de destination des téléchargements affiche entièrement son indication et les segments sélectionnés sont arrondis dans leur piste
- Barre latérale plus fluide et plus homogène : le glissement des onglets et des cartes Favoris de l’Accueil fonctionne comme celui des vignettes de favoris (l’élément déplacé laisse sa place vide et glisse vers sa nouvelle place au relâchement), la surbrillance du dossier courant et de l’onglet actif se déplace vers le nouvel élément au lieu de sauter, la ligne Accueil s’aligne avec les onglets et la barre de chemin adjacente, et la teinte d’arrière-plan peut donner à la barre latérale et à la barre supérieure la même couleur que la liste de fichiers, blanche ou sombre (#576, #574)
- Sans le service de recherche, les fichiers ajoutés pendant l’exécution d’Arke sont tout de même trouvés par la recherche dans Ce PC après le redémarrage d’Arke, au lieu de ne l’être qu’après la reconstruction de l’index
- Win+E, lorsqu’Arke est réduit, ramène désormais systématiquement la fenêtre au premier plan, au lieu de la laisser parfois derrière l’autre programme (#573)
- Les fenêtres ouvertes sur un second écran avec une autre échelle d’affichage, comme la fenêtre Propriétés, conservent la taille qui leur a été donnée au lieu d’être mises à l’échelle deux fois (#466)
- Les fichiers de WSL peuvent être copiés vers un lecteur Windows, y compris ceux dont le nom se termine par un point ou un espace ; les liens Linux et autres fichiers spéciaux, que Windows ne peut pas lire, sont répertoriés comme des échecs au lieu de bloquer la copie (#594)
- Les fichiers copiés dans un dossier zip de l’Explorateur de fichiers peuvent désormais être collés dans Arke

## 0.10.3 (2026-11-29)

### Corrections

- Un favori relâché au-dessus de la barre d’onglets revient à sa place au lieu d’être supprimé (#548)
- Les fichiers glissés depuis l’Explorateur de fichiers sur le bord d’un favori y sont désormais déplacés, au lieu que rien ne se passe (#556)
- L’activation de « Ouvrir les dossiers dans Arke » ne crée plus temporairement d’entrée de Registre que certains antivirus signalent comme une attaque (#540)
- Les aperçus Markdown n’affichent plus les balises HTML sous forme de texte : les images affichent leur description, les balises englobantes sont masquées et les longs textes d’une colonne de tableau centrée passent à la ligne au lieu de déborder sur la colonne suivante (#547)
- Propriétés commence le calcul d’un dossier ou d’un lecteur dès la lecture de l’élément, au lieu d’attendre l’image et le nom du programme : la taille s’affiche plus tôt et la fenêtre reste réactive
- Pour un lecteur, Propriétés compte désormais en parallèle les dossiers ignorés par l’index de recherche (dossiers de compilation) et affiche la progression des totaux au lieu de sembler bloquée
- Les lecteurs d’écran peuvent utiliser davantage de fonctions d’Arke : chaque version de la page Nouveautés indique si elle est développée et ses notes peuvent être lues, le guide de configuration reçoit le focus à son ouverture (Tab y reste, Esc le ferme et le focus revient à son emplacement précédent), et les menus Trier et Options d’affichage s’ouvrent au clavier sur l’option cochée, avec les touches fléchées pour se déplacer, Enter ou Space pour choisir et Esc pour fermer (#322)
- Un sous-menu du menu contextuel se ferme désormais lorsque le pointeur s’immobilise sur les boutons à icône situés sous les lignes (#549)

## 0.10.2 (2026-11-28)

### Corrections

- En affichage en colonnes, la première colonne à la racine d’un lecteur affiche désormais les lecteurs de l’ordinateur au lieu de rester vide (#523)
- En affichage en colonnes, la colonne parente se met désormais à jour lorsque des fichiers y sont copiés ou déplacés, ou qu’ils sont modifiés ailleurs, et F5 l’actualise (#524, #430)
- La liste des raccourcis nomme désormais Ctrl+Shift+F « Rechercher dans les sous-dossiers », afin de pouvoir le trouver d’après sa fonction (#514)
- La connexion à une adresse WebDAV ou SFTP saisie sans nom d’utilisateur ouvre désormais le dossier au lieu de redemander une connexion
- Le bord de la barre latérale et les autres séparateurs s’illuminent lorsque le pointeur se trouve n’importe où au-dessus d’eux, et le glissement s’arrête au relâchement du bouton, où que ce soit
- L’Accueil n’affiche plus les cartes Favoris lorsque la section Favoris est masquée dans la barre latérale (#539)
- L’ouverture d’un nouvel onglet Accueil ne transforme plus l’onglet Accueil actif en dossier utilisateur ; plusieurs onglets peuvent afficher l’Accueil en même temps (#530)
- Les boutons à icône au bas du menu contextuel n’affichent plus une lettre comme « (N) » après leur nom en chinois et en japonais ; lorsque les touches d’accès sont affichées, la lettre apparaît en petit à côté de l’icône du bouton (#422)
- Les dossiers de certains lecteurs réseau (NAS) ne se rechargent plus en boucle, ce qui faisait scintiller la barre d’adresse (#536)
- Les fichiers ouverts depuis Arke apparaissent désormais dans les éléments récents de Windows et dans la liste de raccourcis de la barre des tâches de l’application utilisée pour les ouvrir, comme avec l’Explorateur de fichiers (#532)
- Les outils d’affichage de la ligne du volet cèdent eux aussi la place à la barre de chemin : lorsque la ligne se rétrécit, le sélecteur d’affichage se réduit au bouton des options d’affichage, puis Trier passe dans « ⋯ » (avec la colonne et le sens actuels cochés), le nombre d’éléments est omis et, en affichage fractionné, la navigation synchronisée et la comparaison passent dans « ⋯ » (cochées lorsqu’elles sont actives), le tout avant les boutons de la sélection et bien avant que la barre de chemin ne perde un niveau (#474, #528)
- Le lecteur ne scintille plus dans la barre de chemin lorsque ses niveaux se replient dans « … » à mesure que le volet se rétrécit (#538)
- La copie ou la découpe de fichiers depuis un téléphone ou un autre emplacement distant ne télécharge plus tout au préalable : le collage les transfère en continu, avec suivi de progression et sans limite de taille, y compris vers l’Explorateur de fichiers. Les copies temporaires restantes sont nettoyées (#529)
- Lorsque la ligne du volet se rétrécit, le résumé de la sélection se raccourcit d’abord, puis ses boutons passent dans « ⋯ » un par un, en commençant par le moins utilisé, au lieu de tous en même temps ; la barre de chemin conserve ses niveaux jusqu’à ce qu’il ne reste que « ⋯ » (#528, #388)
- Avec de nombreux onglets en haut, ceux-ci ne rétrécissent plus au point de réduire leur titre à une ou deux lettres : en deçà d’une largeur lisible, les onglets défilent, avec des boutons fléchés aux deux extrémités de la barre, et les onglets inactifs ne réservent plus d’espace vide à un bouton de fermeture masqué (#533, #541)
- Les mises à jour automatiques recherchent désormais une nouvelle version environ une fois par heure au lieu d’une fois par jour : une version publiée après une autre le même jour apparaît donc dans l’heure

## 0.10.1 (2026-11-27)

### Corrections

- Avec l’ouverture par simple clic, Alt+click (ou Alt+double-click) ouvre les Propriétés de l’élément, comme dans l’Explorateur de fichiers (#493)
- Précédent et Suivant passent désormais aussi par l’Accueil et la Corbeille, comme par n’importe quel dossier (#490)
- Un dossier cloud (comme WPS Cloud), que son programme de synchronisation remplit quelques secondes après son ouverture, affiche désormais les fichiers à mesure qu’ils arrivent, au lieu de rester vide jusqu’à ce que vous le quittiez et y reveniez (#319)
- Tant que la boîte de dialogue de conflit de noms est ouverte, la notification n’indique plus que le déplacement ou la copie est terminé et le décompte final reflète vos choix
- Les vignettes de favoris sont désormais rattachées à Favoris : masquer Accueil ne les masque plus, tandis que masquer Favoris masque à la fois les vignettes et la liste. Si vous masquiez Accueil uniquement pour vous débarrasser des vignettes, masquez plutôt Favoris (#463)
- L’option « Dossiers : avant les fichiers » replace les dossiers après les fichiers lors d’un tri décroissant, comme dans l’Explorateur de fichiers. La nouvelle option « Toujours en premier » les maintient en tête dans les deux sens de tri ; si vous préfériez le comportement de la 0.10, choisissez-la dans Paramètres (#499, #435, #386)
- Les menus plus hauts que l’écran sont désormais ajustés à celui-ci et peuvent défiler, afin que tous les éléments soient accessibles ; les boutons Couper, Copier, Renommer et Supprimer restent visibles, et les touches Home et End permettent d’atteindre le premier et le dernier élément
- Les boutons de souris Précédent et Suivant se déclenchent désormais au relâchement, comme dans l’Explorateur de fichiers et les navigateurs, et non à l’appui (#497)
- La fenêtre Propriétés s’ouvre désormais sur le même écran que la fenêtre à partir de laquelle elle a été ouverte (#466)
- Maintenir Shift tout en cliquant sur Supprimer entraîne une suppression définitive après confirmation, et la touche Space valide la boîte de dialogue « Supprimer définitivement ? », comme dans l’Explorateur de fichiers (#517, #422)

## 0.10.0 (2026-11-27)

### Nouvelles fonctionnalités

- Lors de la compression de plusieurs éléments, l’archive prend le nom de leur dossier ; la nouvelle archive est sélectionnée et prête à être renommée (#409)
- Les copies et les déplacements, ainsi que Space, peuvent être confiés au programme de votre choix indiqué dans Paramètres (un programme de copie externe et un programme d’aperçu, chacun sous la forme d’une ligne de commande avec des espaces réservés tels que `{sources}`, `{dest}` et `{file}`). Ces réglages remplacent les boutons bascule TeraCopy et QuickLook, qui sont convertis automatiquement. « Ouvrir avec » n’affiche plus automatiquement VS Code, Zed et Cursor ; ajoutez-y vous-même les programmes de votre choix
- Lorsque plusieurs archives sont sélectionnées, la commande Extraire place le contenu de chacune dans son propre dossier ; une extraction ou une compression lancée pendant qu’une autre est en cours attend son tour dans le centre des opérations (où elle peut être annulée) au lieu d’être refusée ; l’extraction des archives zip contenant de nombreux fichiers est plus rapide sur SSD (#407)
- Le menu contextuel dispose désormais de touches d’accès : appuyez sur la lettre soulignée d’un élément pour le choisir ; les éléments qui partagent une lettre sont activés à tour de rôle (#422)
- Un double-clic sur la colonne Emplacement d’un résultat de recherche ouvre son dossier avec l’élément sélectionné ; un double-clic ailleurs sur la ligne ouvre toujours l’élément (#398)
- Les résultats de recherche peuvent faire l’objet d’une sélection multiple comme les éléments d’un dossier, avec Ctrl+A, un Ctrl+clic ou un Shift+clic, les touches Shift+flèches, ou en traçant un rectangle de sélection ; la copie, la coupe, la suppression, le glisser-déposer, le menu contextuel et « Ajouter à l’étagère » s’appliquent à tous les résultats sélectionnés, même s’ils proviennent de dossiers différents (#413)
- Un clic droit sur l’en-tête d’une section de la barre latérale ouvre le menu permettant de choisir les sections affichées ; une section masquée peut ainsi être réaffichée même lorsque la barre latérale ne comporte aucun espace vide (#465)
- Paramètres dispose d’une zone de recherche : saisissez du texte pour trouver un paramètre sur n’importe quelle page, dans votre langue ou en anglais, puis sélectionnez-le pour y accéder (Ctrl+F) (#400)
- Un assistant de configuration s’ouvre au premier lancement : choisissez le gestionnaire de fichiers que vous utilisiez (Explorateur de fichiers, Total/Double Commander, Directory Opus/XYplorer ou Finder) pour configurer Arke de la même façon, choisissez l’apparence, décidez si Arke ouvre vos dossiers et importez vos éléments épinglés à l’Accès rapide. Il peut être rouvert depuis Paramètres › À propos et depuis la palette de commandes
- Sur les nouvelles installations, l’arborescence de la barre latérale n’est plus développée pour suivre le dossier actif ; un clic droit dans l’espace vide de la barre latérale donne accès à « Développer jusqu’au dossier ouvert » pour activer ou désactiver ce comportement (#416)
- La liste des emplacements de la barre latérale utilise la même barre de défilement que la liste des onglets lorsqu’elle manque de place ; faites glisser la barre ou cliquez dessus pour un défilement précis (#427)
- Tab et Shift+Tab permettent de parcourir les listes de fichiers, la barre latérale, la barre d’adresse, les boutons de la barre d’outils et la zone de recherche ; l’autre volet d’un affichage fractionné est ainsi accessible avec un seul appui sur Tab (#322)

### Corrections

- Une instance d’Arke lancée en tant qu’administrateur par un autre programme se rouvre désormais avec les droits de l’utilisateur au lieu de conserver des privilèges élevés
- Les boutons Précédent et Suivant indiquent désormais le nom du dossier de destination, et les onglets de la barre latérale affichent le chemin d’accès complet de leur dossier au survol
- Les caractères chinois, japonais et coréens adoptent la graphie de la langue de l’interface : Windows choisit la police de substitution adaptée au lieu d’utiliser une liste fixe
- Les dossiers cloud tels que WPS Cloud affichent leurs fichiers uniquement en ligne dès leur ouverture, et les fichiers synchronisés n’affichent plus l’indicateur rouge « non synchronisé » (#319)
- En mode Colonnes, faire glisser des éléments vers un dossier ou vers l’espace vide de la colonne parente les déplace ou les copie désormais à cet emplacement, et maintenir un glisser-déposer sur le « … » de la barre d’adresse affiche ses niveaux comme cibles de dépôt (#430)
- La densité de liste compacte est désormais aussi resserrée que le mode compact de l’Explorateur de fichiers, et les dossiers, emplacements et onglets de la barre latérale suivent également cette densité (#438)
- La recherche dans les fichiers (`content:`) est plus rapide
- Ctrl+F dans la zone de recherche permet de revenir à la recherche dans ce dossier après Ctrl+K ou Ctrl+Shift+F (#388)
- Ctrl+Shift+V colle désormais dans la barre d’adresse, la zone de recherche, la zone de renommage et les autres zones de texte, comme Ctrl+V (#428)
- En mode Détails, l’en-tête et les lignes restent désormais alignés lors du défilement horizontal, même après un défilement au-delà de la fin ou lorsque les colonnes tiennent de nouveau, et les barres de défilement restent entièrement dessinées lorsque l’option « Toujours afficher les barres de défilement » de Windows est activée (toujours sous Windows 10) (#454)
- Après un double-clic, des clics rapides successifs n’ouvrent plus un élément à chaque fois (#425)
- Le glissement d’un fichier ne commence désormais qu’après la même distance que dans l’Explorateur de fichiers (paramètre de glissement de votre système, généralement 4 px), si bien qu’un clic légèrement tremblant ne le déplace plus par accident
- Le programme d’aperçu externe est également accessible par un canal nommé, si bien qu’un programme déjà en cours d’exécution ouvre instantanément les aperçus ; une ligne de commande placée après `||` le démarre lorsqu’il n’est pas en cours d’exécution. Les paramètres QuickLook de la version 0.9 sont convertis en conséquence
- F6 dans la barre latérale place le focus sur la ligne du dossier actuel, ou sur le dossier le plus proche au-dessus, sans ouvrir l’arborescence (#416)
- Lorsque les dossiers sont placés avant les fichiers, ils restent désormais en haut même en ordre décroissant (#435, #386)
- Les cartes de la page Accueil s’ouvrent par un double-clic, ou par un simple clic lorsque « Ouvrir les éléments par un simple clic » est activé, comme les fichiers récents (#426)
- La page Accueil se pilote au clavier : Tab affiche un anneau de focus sur une carte, les touches fléchées permettent de passer d’une carte à l’autre, Enter en ouvre une et Shift+F10 ouvre son menu, et les lecteurs d’écran lisent la carte sous l’anneau (#322)
- La touche Tab ne reste plus bloquée sur la page Accueil : elle parcourt les sections de la page, puis passe aux autres parties de la fenêtre et, sur la page Corbeille, elle permet également de passer à la suite (#322)
- L’index de recherche de l’ensemble du PC est reconstruit une fois après la mise à jour (les résultats indiquent qu’ils peuvent être incomplets jusqu’à la fin de l’opération) ; il occupe désormais environ un cinquième de mémoire en moins, et la première recherche après le démarrage d’Arke dépend moins des temps d’accès au disque
- Dans le thème clair, les menus, info-bulles, boîtes de dialogue, menus volants et notes n’ont plus de contour dessiné : une ombre douce au ras des bords les distingue, leur donnant un effet de relief plutôt qu’un contour (#403)
- La liste des fichiers commence un peu plus loin de la barre latérale et la surbrillance d’une ligne laisse un petit espace jusqu’à la suivante, comme dans l’Explorateur de fichiers, si bien qu’une sélection par rectangle commencée à côté de la barre latérale ne sélectionne plus un fichier (#448)
- Dans le menu contextuel, Ouvrir dans Terminal est sélectionné avec T, comme dans l’Explorateur de fichiers, et Shift combiné à la lettre de Supprimer supprime définitivement après confirmation, comme Shift+Delete (#422)
- Les entrées de menu contextuel des extensions qui n’apparaissent qu’avec les indicateurs de menu de l’Explorateur de fichiers, comme celles de FastCopy, s’affichent désormais (#439)
- Nouvel onglet est désormais un « + » dans l’en-tête Onglets de la barre latérale, ce qui laisse la ligne aux onglets (#301)
- Le centre des opérations est plus ordonné : son en-tête s’aligne sur la liste et propose toujours Suspendre la file d’attente et Effacer les opérations terminées, une ligne sépare chaque opération, les icônes et les boutons sont centrés sur leur opération, et un nom de fichier long est raccourci plutôt que le nombre d’éléments ; la note de progression en bas garde son texte sur une seule ligne ; les boîtes de dialogue, menus volants, notes et aperçus de glisser-déposer ont une ombre plus douce et plus naturelle (#403)
- Arke ne se ferme plus juste après son démarrage sur les installations de Windows dont certains composants système ont été supprimés (comme l’API des fichiers cloud) ; ces fonctionnalités sont simplement désactivées (#462)
- Les images s’ouvrent de nouveau dans la Visionneuse de photos Windows au lieu de rester bloquées sur Chargement (#412)
- L’aperçu et les détails suivent un fichier que vous enregistrez de nouveau, que le programme l’écrive sur place ou le remplace (#434)
- Le volet d’aperçu et Quick Look affichent plus rapidement les fichiers texte et journaux volumineux : seules les lignes à l’écran sont mises en page, et le défilement au-delà des premiers 64 Ko se poursuit dans le reste du fichier
- La suppression définitive de nombreux fichiers (Shift+Delete, vidage de la Corbeille) est plus rapide
- Les lecteurs USB, les cartes SD et les disques RAM affichent désormais des miniatures et la taille des dossiers, comme les lecteurs internes
- Le texte d’invite de la zone de recherche commence désormais toujours par « Rechercher », quelle que soit l’étendue choisie : le dossier, ses sous-dossiers ou ce PC (#388)
- Lorsque des éléments sont sélectionnés, la ligne du volet regroupe ses boutons dans « ⋯ » avant qu’ils ne compriment la barre d’adresse, afin que les dossiers parents restent accessibles (#388)
- Les icônes de fichiers fournies par Windows sont dessinées à la taille affichée, si bien que les lignes fines ne sont plus tronquées sur le bord gauche (#455)
- Le suivi du dossier actuel dans la barre latérale n’ouvre que l’arborescence de Ce PC : la ligne d’un favori reste dans l’état où vous l’avez laissée, un favori correspondant au dossier actuel devient la ligne sélectionnée, et un favori et le même dossier sous Ce PC s’ouvrent et se ferment indépendamment ; la barre latérale fait défiler jusqu’à la ligne du dossier à cet endroit, même à l’intérieur d’un favori (#424)
- La ligne entre les emplacements et les onglets de la barre latérale remonte désormais sous les emplacements lorsque ceux-ci raccourcissent (section réduite, Réseau masqué), au lieu de laisser un espace vide (#453)
- En mode « Ouvrir les éléments par un simple clic », chaque clic ouvre désormais un élément : des clics rapides permettent donc de descendre de plusieurs niveaux de dossiers, comme dans l’Explorateur de fichiers (#425)
- Paramètres › À propos comporte un bouton « Ajouter une étoile à Arke sur GitHub » et la section Nouveautés se termine par une courte ligne à ce sujet ; tous deux ouvrent uniquement la page GitHub d’Arke. La section Nouveautés est également utilisable au clavier : Tab et Shift+Tab permettent de parcourir les versions et les liens, Space et Enter les activent
- Les dossiers réseau (`\\server\share`, lecteurs mappés) ouverts depuis d’autres programmes arrivent désormais directement dans Arke sans que la fenêtre de l’Explorateur de fichiers ne s’affiche au préalable ; si Arke ne peut pas en ouvrir un, il est renvoyé vers l’Explorateur de fichiers (#285)
- La zone de contenu est plus proche des bords de la fenêtre, comme la page dans Edge, avec des coins plus petits ; la densité de liste compacte la rapproche encore davantage et la densité confortable conserve l’ancien espacement (#429)
- La colonne Type utilise les noms que Windows attribue aux types de fichiers : son contenu se lit et se trie comme dans l’Explorateur de fichiers, et elle affiche les noms que vous avez personnalisés
- Correction du glisser-déposer d’un lien depuis la barre d’adresse d’un navigateur, ou d’autres fichiers virtuels, vers un dossier situé sur un autre lecteur : le fichier est créé au lieu d’un échec avec une erreur de mode de thread (#461)
- Une seule entrée sous Ce PC pour les lecteurs USB et les disques externes, sans doublon comme périphérique portable (#437)
- Correction de l’affichage d’un fichier glissé hors d’un dossier zip ou d’un autre programme : sa taille n’est plus présentée comme un nombre d’éléments pendant sa préparation, et l’opération se termine avec un seul élément au lieu de deux (#456)
- Correction du blocage de la copie ou du collage de fichiers volumineux depuis des programmes de contrôle à distance comme NetEase UU Remote pendant la préparation des éléments ; Annuler interrompt désormais ce type de copie immédiatement (#456)
- Sous Windows 10, la fenêtre a retrouvé sa bordure supérieure (#420)

## 0.9.2 (2026-11-25)

### Corrections

- Les dossiers de lecteurs cloud dont l’application de synchronisation n’ajoute les fichiers disponibles uniquement en ligne qu’après ouverture du dossier dans l’Explorateur de fichiers (comme WPS Cloud) affichent désormais ces fichiers dans Arke aussi, sans ouverture préalable du dossier dans l’Explorateur de fichiers (#319)
- Avec l’option « Ouvrir les dossiers dans Arke » activée, transmission directe des dossiers ouverts depuis d’autres programmes à l’instance d’Arke en cours d’exécution, sans relance de l’application ; « Ouvrir l’emplacement du fichier » fonctionne ainsi aussi dans les programmes qui bloquent le lancement d’autres programmes, comme WPS Office (#340)
- Possibilité de masquer la section Réseau de la barre latérale, comme Favoris et Ce PC : clic droit sur son titre, puis clic droit dans une zone vide de la barre latérale pour la réafficher. Les lecteurs réseau mappés apparaissent alors sous Ce PC, comme dans l’Explorateur de fichiers (#387)
- Affichage de ciseaux dans le message de progression en bas de la fenêtre lors du déplacement de fichiers, comme dans le centre des opérations, au lieu de l’icône de copie (#403)
- Ouverture des dossiers accessibles par un point de jonction, comme `current` de Scoop, dans l’instance d’Arke lancée par le programme d’installation après une installation ou une mise à jour, et dans les terminaux qu’il ouvre, au lieu d’un échec avec l’erreur 448. Les fichiers associés à une application installée avec Scoop s’ouvrent dans celle-ci au lieu d’afficher la demande de choix d’application (#406, #392)
- Recherche dans les sous-dossiers ou dans Ce PC limitée aux noms contenant le texte tel que saisi ; les noms qui ont seulement quelques lettres en commun sont placés sous une ligne « Résultats similaires » repliée, et s’affichent immédiatement si rien ne correspond exactement. Commencez par `'` pour n’obtenir que des correspondances exactes (#396)
- Affichage permanent de la ligne entre les emplacements et les onglets de la barre latérale, afin qu’elle puisse être repérée et déplacée par glissement ; un clic sans glissement ne fige plus la hauteur des emplacements
- Avec l’option « Ouvrir les dossiers dans Arke » activée, ouverture dans Arke d’un dossier ouvert par un autre programme avec `explorer.exe <folder>` (ou `/select,` un fichier, ou la Corbeille), sans affichage préalable de la fenêtre de l’Explorateur de fichiers (#285)
- Poursuite de l’extension de la sélection de texte par glissement dans un champ de texte lorsque le pointeur quitte le champ (#410)

## 0.9.1 (2026-11-25)

### Corrections

- Dans le thème sombre, les icônes sombres que Windows attribue à ses éléments de menu sous « Afficher plus d’options » (comme Partager) sont désormais dessinées avec la couleur du texte afin d’être visibles (#394)
- Un lien dont la cible contient des caractères Unicode non valides affiche désormais cette cible et permet de l’ouvrir, au lieu d’un chemin altéré pointant vers un emplacement inexistant
- Démarrage d’Arke lorsqu’il est sollicité pour ouvrir un dossier dont le nom est autorisé par Windows mais n’est pas un nom Unicode valide, au lieu d’une fermeture immédiate
- Lors du retrait d’un lecteur alors qu’un onglet affiche la Corbeille, aucun élément de ce lecteur ne suit plus l’onglet vers votre dossier utilisateur
- Le déplacement d’éléments vers une Corbeille contenant de nombreux éléments ne prend plus des dizaines de secondes ; lorsqu’elle est pleine, les éléments les plus anciens font place aux nouveaux, comme dans l’Explorateur de fichiers (#379)
- Prise en charge des lecteurs d’écran comme NVDA par Arke : la liste des fichiers, la barre latérale, la barre d’adresse, les Paramètres et le menu contextuel sont annoncés au fil du déplacement du focus, au lieu de rester silencieux (#322)
- Placement du point d’insertion à l’endroit cliqué dans la zone de recherche pendant la saisie, au lieu de la sélection de tout le texte (#390)
- Utilisation possible des Paramètres au clavier : Tab et Shift+Tab parcourent les contrôles, un anneau indiquant la position, Space et Enter les activent, les flèches choisissent une vignette de thème, d’accent ou de teinte et règlent le curseur d’opacité, Up et Down changent de catégorie, et F6 permet de passer des catégories à la page (#322)
- Écriture sur le disque des Paramètres, des espaces de travail enregistrés, de l’étagère, des modes d’affichage des dossiers et de l’historique de recherche avant remplacement de l’ancien fichier : une coupure de courant juste après une modification ne peut plus les laisser vides
- Annonce par les lecteurs d’écran de chaque dossier de l’arborescence de la barre latérale à sa profondeur réelle, au lieu de « niveau 1 », et fin de l’annonce « non sélectionné » une ligne sur deux (#322)
- Possibilité pour les lanceurs et les scripts d’interroger Arke avec `state` sans récupérer les éléments sélectionnés (`"selection": false`), afin que les outils qui n’ont besoin que des dossiers ouverts restent rapides même lorsque des milliers de fichiers sont sélectionnés
- Fin de la troncature des messages d’erreur longs : lorsque le texte ne tient pas à côté des boutons, ceux-ci passent en dessous et le message occupe toute la largeur de la notification
- Utilisation possible des boutons de la barre d’outils au clavier : F6 marque désormais un arrêt sur la barre d’outils après la barre de chemin, Left et Right passent d’un bouton à l’autre avec un anneau indiquant la position, Space et Enter les activent, et Esc revient à la liste des fichiers ; les lecteurs d’écran annoncent le bouton actif (#322)

## 0.9.0 (2026-11-24)

### Nouvelles fonctionnalités

- Ouverture d’une nouvelle fenêtre sur le dossier actif avec Ctrl+N (#314)
- Tri aligné sur celui de l’Explorateur de fichiers : avec les dossiers en premier, un tri décroissant (par nom, date, taille, etc.) place les dossiers après les fichiers, de sorte que les fichiers les plus récents apparaissent en premier lors d’un tri par date ; lors d’un tri par type, les dossiers restent en premier (#177)
- Ouverture du dossier Téléchargements avec un tri par Date de modification, du plus récent au plus ancien, comme dans l’Explorateur de fichiers, jusqu’au choix d’un autre tri dans ce dossier (#248)
- Lors d’un regroupement par date, placement des dossiers dans la section de leur date comme les fichiers, après ceux-ci quand le tri est du plus récent au plus ancien et avant eux quand il est du plus ancien au plus récent, comme dans l’Explorateur de fichiers (#286)
- Restauration des onglets épinglés au démarrage suivant d’Arke, quel que soit le réglage de « Les nouvelles fenêtres s’ouvrent sur » (#298)
- Lors d’un renommage, enregistrement du nom avec Tab et passage au renommage de l’élément suivant ; Shift+Tab revient au précédent (#310)
- Accès à la barre latérale pour les lecteurs d’écran et au clavier : F6 (Shift+F6 pour revenir en arrière) fait circuler entre la liste des fichiers, la barre latérale, la barre de chemin et la zone de recherche ; dans la barre latérale, les touches fléchées passent d’une ligne à l’autre, Right et Left développent et réduisent, et Enter ouvre. Les lecteurs d’écran peuvent ouvrir et développer les lignes de la barre latérale même lorsqu’un défilement les a sorties de la zone visible (#322)
- Extraction possible des fichiers zip et 7z créés par 7-Zip, WinRAR, Bandizip et d’autres logiciels, même avec une méthode de compression autre que la méthode habituelle : Deflate64, BZip2, LZMA, XZ, zstd et PPMd dans les zip, BZip2 et Deflate dans les 7z. Si Arke ne sait toujours pas lire la méthode de compression, il propose d’ouvrir le fichier avec votre application par défaut (#341)
- Demande du mot de passe lors de l’extraction d’un fichier zip ou 7z protégé par mot de passe, puis nouvelle demande s’il est incorrect ; prise en charge de ZipCrypto et d’AES (#346)
- Ouverture avec `arke.exe --search <text>` d’une fenêtre qui recherche le texte dans tout l’ordinateur (#188)
- Copie de nombreux petits fichiers entre des SSD locaux nettement accélérée : Arke en copie plusieurs à la fois au lieu de les confier un par un à Windows. L’option Copie rapide dans les paramètres permet de désactiver cette fonction
- Réduction et développement des groupes avec le chevron de leur en-tête (ou par un double-clic) ; la navigation au clavier, Sélectionner tout et les sélections de plages avec Shift ignorent les éléments des groupes réduits (#287)
- Possibilité de masquer Accueil, Favoris et Ce PC dans la barre latérale : clic droit sur le titre › Masquer, puis clic droit dans un endroit vide de la barre latérale pour les réafficher ; les onglets récupèrent l’espace libéré, y compris dans la barre latérale réduite (#323)
- Les dossiers nommés par leur desktop.ini, comme Bureau, Documents et Téléchargements dans le dossier utilisateur d’un Windows non anglophone, affichent ce nom comme dans l’Explorateur de fichiers, même lorsqu’un programme ancien a écrit le desktop.ini dans l’encodage hérité de votre langue : la liste l’utilise pour trier, filtrer et accéder rapidement aux dossiers, et le renommage de l’un d’eux modifie ce nom sans changer celui du dossier (#370)
- Le menu contextuel est plus court : Nouveau dossier et Nouveau fichier sont regroupés dans un sous-menu Nouveau, le menu d’un dossier comporte un bouton Nouveau dossier à côté de Couper et Copier, et Déplacer vers un nouveau dossier peut être désactivé dans Paramètres › Menu contextuel (#190)
- Les entrées du menu contextuel, y compris les commandes Windows épinglées, peuvent être réorganisées par glisser-déposer dans Paramètres › Menu contextuel, l’aperçu se mettant à jour pendant le déplacement ; Réinitialiser restaure l’ordre initial ainsi que les entrées désactivées (#263)
- Un sous-menu entier de Plus d’options, comme Envoyer vers ou le sous-menu propre à une application, peut être épinglé au menu principal à l’aide de son bouton d’épinglage, et s’y affiche sous forme de sous-menu (#88)
- Le › placé avant le lecteur dans la barre d’adresse répertorie Accueil, Documents, chaque lecteur avec son espace libre et les partages réseau que vous avez ouverts, pour passer à un autre lecteur depuis la barre d’adresse (#354)
- Un clic droit sur un dossier dans la barre d’adresse affiche le même menu que dans la barre latérale ; pour un lecteur, il contient les entrées du lecteur et Propriétés (#257)
- Les téléphones et autres appareils connectés par USB apparaissent sous Ce PC : ils peuvent être parcourus, des fichiers copiés vers le PC et ouverts. Arke ne fait pour l’instant que lire leur contenu, si bien que rien ne change sur le téléphone (#292)
- Les lecteurs d’écran peuvent exploiter davantage de fonctions d’Arke : les menus, listes déroulantes et cartes extensibles s’ouvrent avec Entrée (tri, options d’affichage, listes de dossiers de la barre d’adresse, tous les paramètres dotés d’une liste, « Plus d’options »), la touche Menu ouvre le menu contextuel, les paramètres ont des titres et leurs descriptions sont lues, les paramètres du menu contextuel et les touches de raccourci ont un nom, et les détails de Propriétés sont lus (#322)
- Les résultats de recherche dans les sous-dossiers et dans l’ensemble de Ce PC peuvent être triés en cliquant sur l’en-tête Nom, Emplacement, Modifié ou Taille ; un troisième clic rétablit le tri par pertinence (#55, #217)
- Un bouton Trier à côté du sélecteur d’affichage et Trier par dans le menu contextuel d’une zone vide permettent de trier la liste par nom, date, type, taille et plus encore, par ordre croissant ou décroissant, dans tous les modes d’affichage (#179)
- Les onglets verticaux disposent d’une barre de défilement lorsqu’ils manquent de place, et la liste défile pour afficher l’onglet actif (#323)
- Les mises à jour sont signées : Arke n’installe que les téléchargements signés avec sa propre clé et n’affiche que les notes de mise à jour signées avec celle-ci. Lorsque GitHub est lent ou bloqué, Paramètres › À propos › Mises à jour › Itinéraire de téléchargement achemine les recherches de mises à jour et les téléchargements via un miroir ou un proxy HTTP de votre choix, et indique quand il a dû recourir directement à GitHub (#249)
- Les onglets affichent le nom de l’espace de travail enregistré depuis lequel la fenêtre a été ouverte ou sous lequel elle a été enregistrée en dernier, à côté du titre Onglets ou, lorsque les onglets sont en haut, avant le bouton Espaces de travail (#269)

### Corrections

- Lorsque « Ouvrir les éléments d’un simple clic » est activé, un nouveau bouton bascule situé dessous désactive la sélection de l’élément survolé par le pointeur, comme dans l’Explorateur de fichiers de Windows 11 ; le survol au doigt ou au stylet ne sélectionne plus d’élément (#46)
- Alt+double-clic sur un élément ouvre ses propriétés, comme dans l’Explorateur de fichiers (#337)
- `--api run` met Arke au premier plan pour les commandes qui déplacent le focus, comme les champs de recherche et la palette de commandes
- Tant qu’une boîte de dialogue de confirmation est ouverte, il n’est plus possible de cliquer sur les éléments situés derrière elle, de les survoler ou de les faire défiler, et elle couvre toute la fenêtre (#368)
- Les vignettes de favoris de la barre latérale s’affichent par quatre, trois ou deux par ligne selon sa largeur, afin que chacune offre assez de place pour un nom lisible, au lieu de quatre par ligne dès qu’il y en a plus de six (#371)
- Les fichiers récents dans Accueil respectent désormais « Simple clic pour ouvrir » : un clic sélectionne, un double-clic ouvre (#308)
- À la première ouverture de « Plus d’options », une ligne à la fin explique que l’épingle placée à côté d’une commande la maintient dans le menu principal
- Un lecteur ou un dossier connu de la liste des favoris s’affiche avec son nom et son icône, comme sur les vignettes (« Disque local (C:) » au lieu de « C:\ ») (#371)
- Une commande épinglée « Exécuter en tant qu’administrateur » n’apparaît plus un instant pour les fichiers auxquels elle ne s’applique pas, comme les fichiers zip, avant de disparaître : à l’ouverture du menu, une commande épinglée n’est affichée que pour les types d’éléments pour lesquels elle apparaissait auparavant (#325)
- La Corbeille, une fois retirée des favoris, peut être rajoutée par un clic droit sur un emplacement vide de la barre latérale (#308)
- La Corbeille ne se ferme plus lorsque le lecteur du dossier sous-jacent est retiré ; seul le dossier en arrière-plan est déplacé vers votre dossier utilisateur
- Le tri des noms et de la colonne Type suit celui de l’Explorateur de fichiers dans votre langue, y compris pour le japonais, le chinois et d’autres systèmes d’écriture, ainsi que pour les symboles et les caractères pleine chasse (#331)
- La carte de paramètres « Position des onglets » s’appelle désormais « Onglets et barre latérale »

## 0.8.1 (2026-11-23)

### Corrections

- Arke dresse la liste « Envoyer vers » à partir de son dossier : les commandes Envoyer vers épinglées apparaissent aussitôt et ne disparaissent plus, « Afficher plus d’options » s’ouvre plus vite et son sous-menu Envoyer vers est toujours complet ; une source lue partiellement ne fait plus disparaître de commande épinglée (#278)
- Les commandes Windows épinglées déjà vues, comme « Exécuter en tant qu’administrateur », figurent dans le menu contextuel dès son ouverture, et non un instant plus tard, avec leurs icônes, même dans le premier menu après le démarrage d’Arke ; le menu d’un élément est lu pendant que le bouton droit est encore enfoncé (#325)
- « Afficher plus d’options » n’attend plus qu’une extension finisse de remplir un sous-menu : il s’ouvre avec le reste, et ces sous-menus sont remplis juste après ; le temps écoulé et ce qui restait à remplir sont consignés dans le journal (#278)
- Juste après l’exécution d’une commande d’« Afficher plus d’options », le clic droit suivant n’attend plus environ une seconde la création d’un nouveau processus de menu : un processus de réserve, maintenu à environ 0.5 MB jusqu’à ce qu’il soit nécessaire, prend aussitôt le relais (#278)
- Les listes groupées ne placent plus les en-têtes de section aux mauvais endroits après le renommage d’un fichier, par exemple lorsqu’un téléchargement se termine (#335)
- Appuyer sur Alt+Tab pendant le déplacement de fichiers n’annule plus le glisser-déposer : celui-ci se poursuit comme un glisser-déposer Windows, et les fichiers peuvent être déposés dans la fenêtre activée, comme dans l’Explorateur de fichiers (#326)
- Un fichier renommé par un simple changement de casse, ou signalé sous son nom court, ne s’affiche plus en double, sans avoir à appuyer sur F5 ; la recherche le trouve également sous son nouveau nom (#310)
- La recherche dans Ce PC consomme moins de mémoire au cours d’une longue session : les fichiers temporaires créés et supprimés depuis la création de l’index ne laissent plus d’enregistrements. Les fichiers d’un nouveau dossier supprimé avec son contenu ne restent plus dans les résultats de recherche jusqu’à la prochaine mise à jour de l’index. Les onglets qui n’effectuent jamais de recherche ne conservent plus de thread de recherche
- Les aperçus PDF conservent au maximum 96 MB de pages rendues pour l’ensemble des onglets, au lieu de jusqu’à 12 pages dans chaque onglet
- Le volet de visualisation ne conserve plus en mémoire vidéo toutes les images qu’il a affichées, ce qui la faisait croître d’environ 7 MB par image jusqu’au redémarrage d’Arke
- Un favori doté d’un nom long reste sur sa vignette, avec un nom tronqué affiché en entier dans l’info-bulle, au lieu d’être placé dans la liste du dessous, d’où le glisser vers les vignettes ne faisait rien et où les nouveaux favoris aux noms longs atterrissaient systématiquement. La liste conserve les éléments que vous y déplacez (#174)
- « Épingler au menu Démarrer » n’apparaît plus sous « Afficher plus d’options » : Windows réserve son exécution à l’Explorateur de fichiers, et elle échouait donc toujours depuis Arke avec « Accès refusé » (#344)
- Le menu d’une zone vide d’un dossier comporte Propriétés, qui ouvre la fenêtre d’Arke pour ce dossier (comme Alt+Enter sans sélection) au lieu de la boîte de dialogue de l’Explorateur de fichiers accessible depuis « Afficher plus d’options »
- Les polices dont le nom n’existe que dans une autre langue (certaines polices chinoises) apparaissent dans la liste des polices au lieu d’en être exclues (#343)
- Un échec du téléchargement d’une mise à jour indique la cause (délai d’attente dépassé, nom non résolu, connexion impossible) au lieu d’afficher une raison vide (#343)
- La mise à jour ou le redémarrage du service de recherche ne reconstruit plus la totalité de l’index : une fois le service rétabli, la recherche reprend la prise en compte des modifications là où elle s’était arrêtée, y compris celles effectuées entre-temps (#343)
- La page Corbeille affiche les éléments supprimés des lecteurs exFAT et FAT (la plupart des lecteurs portables) et permet de les supprimer définitivement ; elle ne répertoriait que les éléments des lecteurs NTFS (#330)
- Une clé USB ou un lecteur portable branché pendant l’exécution d’Arke apparaît immédiatement dans la barre latérale et en disparaît dès son retrait, au lieu de devoir attendre un redémarrage (#330, #356, #359)
- La désinstallation d’Arke installé avec Scoop restitue les dossiers à l’Explorateur de fichiers : Scoop exécute la suppression depuis le dossier de version alors que l’inscription pointe via son lien `current` ; les deux étaient donc pris pour des copies différentes et les dossiers continuaient à s’ouvrir dans la copie supprimée d’Arke
- Avec l’UAC désactivé (tous les programmes, Explorateur de fichiers compris, s’exécutant en tant qu’administrateur), les dossiers ouverts depuis d’autres programmes s’ouvrent de nouveau dans Arke : seule une fenêtre de l’Explorateur de fichiers s’exécutant à un niveau supérieur à celui d’Arke est ignorée (#343)
- La désinstallation d’Arke conserve son dossier de paramètres si la restitution des dossiers à l’Explorateur de fichiers a échoué, même lorsque la suppression des paramètres a été demandée : il contient la sauvegarde de ce qu’il faut rétablir, afin qu’une nouvelle désinstallation puisse aller à son terme au lieu de laisser les dossiers pointer vers la copie supprimée d’Arke (#360)

## 0.8.0 (2026-11-22)

### Nouvelles fonctionnalités

- Un double-clic sur un dossier dans l’arborescence de la barre latérale le développe ou le réduit, comme dans l’Explorateur de fichiers ; le premier clic l’ouvre toujours. (#242)
- L’arborescence des dossiers sous Ce PC suit le dossier actif : elle se déploie jusqu’à lui et le sélectionne, en faisant défiler l’affichage pour le rendre visible si nécessaire, puis referme ce qu’elle a ouvert lorsque vous allez ailleurs. Les dossiers que vous avez développés vous-même restent ouverts. (#241)
- Les vignettes de favoris se déplacent comme les icônes d’applications sur un téléphone : une vignette que l’on fait glisser se soulève sous le pointeur, les autres s’écartent pour faire de la place et elle se place à son nouvel emplacement lorsque vous relâchez. Pour retirer un favori, faites-le glisser (vignette ou entrée de la liste) hors de la barre latérale et relâchez-le, comme pour retirer une application du Dock macOS ; un badge de corbeille indique sa suppression et la notification qui suit propose Annuler.
- Un favori dont le nom ne tient pas sur une vignette est présenté sur une ligne sous les vignettes au lieu d’être tronqué. Il conserve sa place parmi vos favoris et retrouve donc sa vignette lorsque son nom tient à nouveau (barre latérale plus large ou nom plus court). (#174)
- Les favoris peuvent être renommés : clic droit sur une vignette ou une ligne dans les favoris › Renommer. Le nom ne s’affiche que pour le favori (le dossier conserve son propre nom partout ailleurs) ; un nom vide restaure le nom du dossier. (#259)
- Lorsque vous retirez la Corbeille de la barre latérale, un message indique désormais qu’elle se trouve sur la page Accueil, à côté des lecteurs. (#31)
- Les sections Favoris, Ce PC et Réseau de la barre latérale peuvent être réduites individuellement en cliquant sur leur en-tête ; Arke mémorise les sections réduites.
- Accueil affiche vos vignettes de favoris, identiques à celles du haut de la barre latérale et dans le même ordre, avec les mêmes noms, au lieu d’un ensemble fixe de dossiers. (#173)
- Dans les affichages par icônes, la première page d’un PDF sert de miniature. (#33)
- Le volet de visualisation et Quick Look affichent les images SVG et montrent le contenu d’un simple fichier .gz : le nom et la taille du fichier qu’il contient, ainsi que son texte s’il est peu volumineux. (#174)
- Faites glisser la séparation entre l’aperçu et ses détails dans le volet de visualisation pour redimensionner l’aperçu ; double-cliquez dessus pour rétablir la taille initiale. (#174)
- Vous pouvez désormais vous connecter à un serveur WebDAV via http non chiffré après l’avoir autorisé pour cet emplacement précis ; Arke avertit que le mot de passe circule sur le réseau sans chiffrement. (#252)
- Un paramètre détermine ce que fait la fermeture du dernier onglet : fermer la fenêtre (par défaut) ou afficher Accueil dans cet onglet. (#253, #255)
- Lorsque « Ouvrir les éléments d’un simple clic » est activé, le survol d’un élément avec le pointeur le sélectionne, comme dans l’Explorateur de fichiers. (#46)
- Accueil masque ses fichiers récents lorsque « Afficher les fichiers récemment utilisés » est désactivé dans Windows. (#92)
- Les lanceurs et scripts (ALTRun, Listary, AutoHotkey, PowerShell) peuvent, via une interface JSON unique, consulter les fenêtres, onglets et dossiers d’Arke ainsi que sa sélection, ouvrir un dossier avec des éléments sélectionnés et exécuter des commandes : `WM_COPYDATA` vers une fenêtre de classe `ArkeWindow`, ou `arke.exe --api`. Les commandes qui modifient des fichiers ne sont pas disponibles. Voir docs/integration.md. (#193)
- Les dossiers épinglés dans l’Accès rapide de l’Explorateur de fichiers apparaissent désormais aussi dans les favoris d’Arke. Si vous aviez déjà organisé vos favoris, seuls les dossiers épinglés à partir de maintenant sont ajoutés. Arke ne modifie pas l’Accès rapide de Windows. (#45)
- Les opérations terminées n’affichent plus de notification contextuelle ; elles sont répertoriées dans le centre des opérations. Une notification de progression n’apparaît que pour les opérations durant plus de quelques secondes. Le déplacement vers la Corbeille propose toujours Annuler et les échecs restent signalés. (#266)
- Les icônes et miniatures atteignent 256 px avec le curseur de taille ou Ctrl+molette de la souris, au-delà des très grandes icônes. (#267)
- Un clic droit avec Maj enfoncée ajoute à Plus d’options les commandes Windows qui ne s’affichent qu’alors (comme Ouvrir une fenêtre PowerShell ici), comme dans l’Explorateur de fichiers. (#272)
- Sur Accueil, les favoris peuvent être déplacés par glisser-déposer pour être réorganisés (la barre latérale suit) et disposent du même menu contextuel que dans la barre latérale ; les lecteurs et les fichiers récents ont également des menus contextuels. (#173)
- Les lecteurs de la barre latérale et d’Accueil disposent d’un menu lecteur : copier le chemin d’accès, ouvrir dans Terminal ou l’Explorateur de fichiers, éjecter, Formater, Nettoyage de disque et Propriétés.
- La barre latérale réduite ne s’ouvre plus au survol, sauf si l’option est activée (clic droit sur la colonne ou dans Paramètres) ; lorsqu’elle l’est, elle ne s’ouvre qu’une fois le pointeur immobile sur la colonne : viser un lecteur ou un onglet puis cliquer dessus n’ouvre donc plus la barre latérale.
- Arke est désormais disponible en japonais, allemand, espagnol et portugais brésilien. Il suit la langue d’affichage de Windows ; vous pouvez aussi en choisir une dans Paramètres.

### Corrections

- La suppression sur un lecteur `subst`, ou sur un lecteur où la Corbeille est désactivée, demande désormais confirmation dans Arke avant de supprimer définitivement, au lieu que Windows le demande derrière la fenêtre.
- La suppression d’un élément trop volumineux pour la Corbeille demande désormais dans Arke s’il faut le supprimer définitivement, au lieu que Windows le demande derrière la fenêtre ; les autres éléments sont immédiatement placés dans la Corbeille.
- L’affichage Détails groupés conserve ses sections lorsqu’un dossier est développé dans la liste ; les éléments du dossier restent sous celui-ci, dans sa section. (#279)
- Les menus contextuels et les listes déroulantes ont une ombre plus petite et plus douce, plus proche de celle des menus de Windows. (#275)
- Les commandes Windows épinglées issues du Registre (comme Git Bash Here) ou d’applications comme Windows Terminal, VS Code et Zed s’affichent désormais dès l’ouverture du menu et peuvent être exécutées sans attendre le chargement complet du menu Windows. (#278)
- Glisser-déposer des favoris dans la barre latérale : un favori prend la forme de la zone survolée, vignette au-dessus des vignettes ou ligne au-dessus de la liste, et les deux zones lui font de la place à mesure qu’il bouge ; lorsqu’il est une vignette, la liste indique où il peut aller et, lorsqu’il est une ligne, les vignettes font de même. Si vous le relâchez là où rien ne l’accueille, il retourne à sa place ; Annuler après l’avoir fait glisser à l’extérieur l’y replace aussi. Cliquer sur un favori ne fait plus défiler la barre latérale jusqu’à l’arborescence des dossiers.
- La fenêtre Propriétés calcule beaucoup plus rapidement l’espace occupé par un dossier ou un lecteur : à partir de l’index de recherche, en une seule passe, lorsqu’il suit ce lecteur (un lecteur entier en bien moins d’une seconde), sinon par un parcours avec quatre threads (environ 2.6 fois plus rapide sur un lecteur entier).
- Lorsque l’index de recherche ne couvre pas un lecteur, Propriétés calcule l’espace du lecteur à partir de sa table de fichiers via le service d’indexation, comme WizTree (C: passe de plus d’une minute à quelques secondes). Pour un gros dossier, la table de fichiers prend le relais d’un parcours lorsque celui-ci a duré aussi longtemps que la dernière lecture de la table sur ce lecteur, et le premier résultat obtenu est affiché ; l’autre s’arrête aussitôt, si bien qu’un petit dossier n’attend jamais la table. Sur un disque dur, le parcours cède la place à la table au lieu que les deux effectuent des lectures simultanées.
- L’extraction d’un ZIP protégé par mot de passe signale que l’archive est protégée par mot de passe au lieu de la déclarer endommagée. (#282)
- Dans les zones de texte, y compris lors d’un renommage, un double-clic sélectionne un mot et un triple-clic sélectionne tout. (#284)
- Dans Paramètres, les boutons + et Parcourir, qui servent à ajouter un programme à Ouvrir avec, sont alignés sur la zone de texte. (#281)
- Le volet de visualisation conserve les détails d’un dossier ou d’une archive (type, dates, emplacement) sous son contenu, au lieu de ne les afficher que jusqu’au chargement du contenu. (#290)
- Ctrl+click sur un dossier dans la barre latérale, sur Accueil ou dans la barre d’adresse pour l’ouvrir dans un nouvel onglet en arrière-plan, ou Ctrl+Shift+click pour y basculer ; dans la liste de fichiers, où Ctrl+click sélectionne, Ctrl+double-click fait de même. Le clic molette fonctionne aussi désormais dans la barre d’adresse. (#291)
- Une commande épinglée issue du sous-menu propre à une application dans « Afficher plus d’options », comme « Extraire ici » de NanaZip ou WinRAR, s’affiche désormais immédiatement, comme les autres commandes épinglées, au lieu d’attendre le chargement de l’intégralité du menu Windows. (#283)
- Lorsque « Ouvrir les dossiers dans Arke » est activé, une fenêtre de l’Explorateur de fichiers ouverte par un autre programme (un lanceur ouvrant la Corbeille, `explorer.exe <folder>`) est reprise environ une demi-seconde après son apparition, au lieu de rester à l’écran jusqu’à deux secondes. (#285)
- Le tri par taille calcule la taille des dossiers du haut vers le bas de la liste, au lieu de suivre un ordre aléatoire dans lequel un dossier lent pouvait retarder tous les autres.
- Un onglet glissé vers une autre fenêtre d’Arke rejoint la fenêtre située sous le pointeur, même lorsque les fenêtres se chevauchent ou que les écrans utilisent des échelles différentes ; une fenêtre masquée par un autre programme ne le récupère plus.
- La fenêtre Propriétés comptabilise `C:\Users\Default` au lieu d’afficher 0 et, lorsqu’un comptage omet les profils d’autres utilisateurs que vous ne pouvez pas lire (un lecteur, `C:\Users`, le profil d’un autre utilisateur), elle indique désormais « au moins ». Sur un disque dur mécanique, les dossiers sont comptés à partir de la table des fichiers du lecteur en une seule passe au lieu d’être d’abord parcourus (ils ne le sont que lorsque la table ne peut pas les compter), et les dossiers que la table des fichiers ne peut pas compter ne sont plus lus depuis celle-ci en pure perte. La section « Où va l’espace » est présente dès l’ouverture de Propriétés et se remplit une fois le comptage terminé, au lieu d’apparaître d’un seul coup.
- Un PDF endommagé ne peut plus bloquer ni faire planter Arke pendant le chargement des miniatures d’un dossier. L’extraction d’un zip contenant des fichiers protégés par mot de passe échoue désormais dès le départ au lieu de laisser un dossier partiellement extrait. Un fichier nommé simplement `.gz` affiche un nom dans l’aperçu, et la date de modification n’apparaît plus qu’une fois dans les détails de l’aperçu, au lieu de deux.
- Les menus des dossiers de la barre latérale et d’Accueil sont désormais identiques : les favoris (vignettes, lignes de la liste et cartes d’Accueil), les dossiers de l’arborescence, les lecteurs et les emplacements réseau ont les mêmes entrées dans le même ordre, avec Ouvrir dans Terminal, Ouvrir dans l’Explorateur de fichiers Windows, Copier le chemin et Propriétés pour chaque dossier. Ces menus ressemblent aussi à celui de la liste de fichiers : une icône sur chaque ligne, les raccourcis à droite (Ctrl+click pour « Ouvrir dans un nouvel onglet ») et des traits entre les groupes. Les noms de lecteurs conservent leur lettre lorsqu’ils sont tronqués, l’espace libre d’un lecteur dispose d’une info-bulle et l’emplacement « Ajouter aux favoris » n’est plus tronqué. Faire glisser un favori entre les vignettes et la liste n’indique où il peut aller que dans l’autre partie, et l’emplacement de dépôt reste stable à mesure qu’il s’en approche ; la partie quittée se referme simplement. Les lignes de la liste s’écartent pour lui faire de la place, comme les vignettes, et en saisir un alors que les vignettes ont défilé hors de vue ne pousse plus la liste vers le bas. Lorsque la barre latérale défile jusqu’au dossier actuel, elle ne laisse plus une rangée de vignettes coupée en deux en haut.
- Lorsqu’on travaille dans un dossier situé dans un favori ou un dossier épinglé, la barre latérale reste sur le favori au lieu de défiler jusqu’au dossier sous Ce PC (#307). Un nouveau bouton bascule dans Paramètres, sous « Position des onglets » avec les autres options de la barre latérale, empêche Ce PC de s’ouvrir sur le dossier actuel (#299).
- Les noms commençant par un symbole comme `_` ou `(` sont triés avant ceux qui commencent par un chiffre, comme dans l’Explorateur de fichiers (#311).
- Les commandes épinglées provenant d’extensions de menu tierces (comme 7-Zip) s’affichent dès l’ouverture du menu, si elles s’affichaient auparavant pour le même type d’élément, au lieu d’attendre le chargement de l’extension. Une commande que l’extension n’ajoute pas cette fois disparaît dès que celle-ci a répondu. Les commandes épinglées dans un menu en cascade créé dans le Registre (comme le font les gestionnaires de menus contextuels) n’attendent plus non plus l’intégralité du menu Windows : elles s’affichent immédiatement et s’exécutent de façon autonome, y compris celles qu’une version antérieure laissait au menu Windows complet. L’origine d’une commande est mémorisée dès qu’elle est épinglée, ce qui lui permet de s’afficher rapidement dès le menu suivant. (#278)
- Dans une fenêtre étroite, les puces de colonnes de Paramètres › Tri et affichage passent sur plusieurs lignes au lieu de comprimer le titre de la carte jusqu’à une lettre par ligne (#313).
- Les lecteurs amovibles (disques et clés USB) affichent leur nom, comme dans l’Explorateur de fichiers, au lieu de « Disque amovible » (#315).
- Avec les onglets dans la barre latérale, faites glisser la ligne entre les dossiers et les onglets pour donner plus de place à l’un ou à l’autre, comme avec les onglets verticaux de Firefox ; Arke s’en souvient, et un double-clic sur la ligne rétablit automatiquement le partage de l’espace.
- Lors du glissement d’un favori entre les vignettes et la liste : il change de forme fluidement, avec un léger effet de ressort ; une vignette et une ligne se ressemblent désormais ; une vignette déplacée vers la liste puis ramenée à son emplacement vide redevient une vignette ; et les lignes de la liste ne permutent plus en boucle sous un pointeur immobile entre elles.
- L’aperçu n’affiche plus les images externes vers lesquelles pointe un SVG lorsque la balise comporte un préfixe d’espace de noms ; les erreurs de formatage de lecteur sont traduites ; une commande épinglée définie dans le Registre continue de fonctionner aux côtés d’un menu en cascade contenant une commande du même nom.

## 0.7.3 (2026-11-20)

### Corrections

- Les dossiers réseau d’un ordinateur dont le nom n’est pas en caractères latins (chinois, par exemple) s’ouvrent de nouveau au lieu d’afficher « Impossible de trouver un serveur » et de réessayer. Un serveur dont Arke ne peut pas résoudre le nom lui-même n’est plus déclaré injoignable avant que Windows ait tenté de le joindre. (#262)
- Lorsque les dossiers sont développés dans la liste, déposer des éléments sur un fichier situé dans un dossier développé les place dans ce dossier, et non dans le dossier parent. (#260)
- Le défilement à deux doigts sur un pavé tactile fonctionne immédiatement au survol d’une fenêtre d’Arke, même sans cliquer dessus, au lieu de nécessiter d’abord un clic. (#258)

## 0.7.2 (2026-11-20)

### Corrections

- Lorsqu’un serveur réseau est injoignable, le message n’est plus tronqué : il n’indique plus que la raison, qui mentionne déjà le serveur.
- La commande Afficher le fichier de paramètres (Paramètres › À propos) et l’enregistrement d’un rapport de problème dans un fichier affichent désormais le fichier dans Arke plutôt que dans l’Explorateur de fichiers.
- Ouvrir avec… fonctionne de nouveau sous Windows 10 : il affichait « Aucun programme n’est associé à ce type de fichier » au lieu de la liste des applications (#239).
- Le journal ne se remplit plus d’erreurs sans conséquence chaque fois qu’un menu ou la fenêtre Propriétés se ferme, afin que les rapports de problème montrent les erreurs importantes.
- Pendant le chargement d’un dossier, la barre sous le chemin n’affiche plus le nombre d’éléments du dossier d’où vous venez.
- Les info-bulles ne commencent plus sous la pointe du pointeur de la souris, où la flèche en masquait une partie ; elles s’affichent en dessous, comme dans l’Explorateur de fichiers. L’info-bulle du bouton de la barre latérale se place sous le bouton, comme celles des boutons Précédent et Suivant. (#246)
- L’ouverture d’un emplacement réseau que Windows sait déjà injoignable affiche désormais un message avec Réessayer et l’ouvre une fois le serveur de retour, au lieu d’afficher un numéro d’erreur.

## 0.7.1 (2026-11-19)

### Corrections

- Les listes déroulantes de Paramètres s’ouvrent de nouveau juste sous leur bouton, avec la même largeur, au lieu d’être décalées vers le bas de la hauteur d’un bouton, et s’ouvrent sur le bon moniteur lorsque le bouton est à cheval sur deux moniteurs. Le menu d’un filtre de recherche s’aligne sur son bouton, et cliquer n’importe où sur ce bouton le ferme. Les menus de dossiers › de la barre d’adresse s’ouvrent sous la barre, ou au-dessus près du bas de l’écran. Les menus et listes déroulantes ouverts à la souris ne mettent en surbrillance que l’option sous le pointeur ; les touches fléchées partent toujours de l’option actuelle.
- Un fichier pouvait rester collé au pointeur après son ouverture, lorsque le programme dans lequel il s’ouvrait interceptait le relâchement du bouton de la souris, et chaque clic suivant le déplaçait. Un glissement se termine désormais dès que le bouton n’est plus enfoncé, et Esc l’annule toujours.
- Le collage de fichiers copiés dans une session Bureau à distance, d’une pièce jointe Outlook ou d’un fichier dans un dossier zip fonctionne désormais au lieu d’indiquer que le Presse-papiers ne contient aucun fichier. (#221)
- Le volet de visualisation défile désormais horizontalement pour les feuilles de calcul larges et les fichiers CSV ou TSV, avec Shift+wheel, un balayage horizontal ou une barre de défilement en bas, tandis que la molette seule fait toujours défiler vers le haut et le bas.
- Les fichiers dont le type possède sa propre icône, comme les scripts AutoHotkey, ne s’affichent plus sous la forme d’un petit point à la place de l’icône.
- Les notes de publication affichées avant la mise à jour utilisent désormais la langue de l’interface, comme « Nouveautés » après la mise à jour.

## 0.7.0 (2026-11-19)

### Nouvelles fonctionnalités

- « Afficher plus d’options » dans l’espace vide d’un dossier affiche désormais « Donner accès à » avec ses éléments, comme l’Explorateur de fichiers, sans attendre environ 1.5 seconde. Les sous-menus Windows qui ne se remplissent qu’à l’ouverture sont conservés et remplis lorsque vous les ouvrez. (#129)
- Les fichiers glissés depuis des programmes qui ne les conservent pas sur le disque, comme les pièces jointes et messages Outlook, les images provenant d’un navigateur ou les fichiers dans un dossier zip, sont désormais enregistrés dans le dossier sur lequel ils sont déposés, avec suivi de la progression et Annuler dans le centre des opérations. (#206)
- Les partages réseau dans la recherche de Ce PC sont beaucoup plus rapides à indexer et à interroger : les dossiers sont énumérés par grands lots, plusieurs à la fois, un nouveau parcours quotidien ne répertorie que les dossiers susceptibles d’avoir changé, et la recherche de noms ou de contenu de fichiers sous un partage indexé puise les fichiers dans l’index au lieu de parcourir le partage. Les résultats s’affichent pendant que le premier parcours est encore en cours. Les instantanés d’un NAS sont ignorés où qu’ils apparaissent, et un partage ouvert à la fois comme lecteur réseau mappé et comme `\\server\share` n’est indexé qu’une fois.
- Le vidage de la Corbeille et la suppression définitive d’éléments qu’elle contient s’exécutent désormais comme une opération propre à Arke, sans boîte de dialogue Windows : progression et Annuler dans une notification toast et le centre des opérations, et les éléments qui ne peuvent pas être supprimés sont nommés tandis que les autres sont tout de même supprimés. Les éléments que Windows signalait comme « Élément introuvable » (noms se terminant par un point, données déjà disparues) sont désormais supprimés.
- Un onglet épinglé conserve son dossier : l’ouverture d’un autre dossier depuis celui-ci (un sous-dossier, la barre d’adresse, la barre latérale) ouvre plutôt un nouvel onglet à côté, et Précédent depuis ce nouvel onglet ramène à l’onglet épinglé
- L’ouverture d’un dossier dans un nouvel onglet bascule vers l’onglet qui l’affiche déjà au lieu d’en ouvrir un second ; l’option « Un onglet par dossier » de Paramètres désactive ce comportement et « Dupliquer l’onglet » permet toujours d’en créer une copie
- Le menu contextuel d’un onglet permet d’épingler son dossier dans la barre latérale ou de l’en désépingler s’il y figure déjà
- Un paramètre définit le comportement de Ctrl+T : ouvrir la zone Atteindre le dossier, ouvrir un nouvel onglet sur Accueil ou ouvrir un nouvel onglet sur le dossier actif (#90)
- Un clic droit sur le bouton Précédent ou Suivant affiche les dossiers précédents ou suivants ; choisissez-en un pour vous y rendre en une seule étape (#152)
- Les lecteurs réseau mappés, les emplacements réseau récents et les emplacements distants enregistrés peuvent être renommés : cliquez avec le bouton droit sur l’un d’eux dans la barre latérale ou dans Accueil, puis choisissez Renommer (ou appuyez sur F2 lorsqu’il est ouvert). Le nom est conservé uniquement dans Arke : le libellé de lecteur de Windows n’est donc jamais modifié. Il apparaît dans la barre latérale, Accueil, la barre d’adresse, les titres des onglets et des fenêtres, ainsi que dans l’étendue de la recherche. Laissez le nom vide pour restaurer le nom par défaut.
- Les zones de texte disposent désormais d’un menu contextuel avec Annuler, Couper, Copier, Coller, Supprimer et Sélectionner tout, dans la zone de renommage et lors de la modification de l’adresse. Ctrl+Z annule la saisie dans une zone de texte.
- Mode fenêtre unique, activé par défaut : l’ouverture de dossiers depuis d’autres applications, Win+E et le fait de relancer Arke ouvrent un onglet dans la dernière fenêtre utilisée (« Ouvrir dans une nouvelle fenêtre » ouvre toujours une nouvelle fenêtre). Derniers onglets mémorise désormais toutes les fenêtres ouvertes, pas seulement la dernière fermée, et les restaure toutes.
- La barre d’adresse s’étend désormais sur la ligne de titre jusqu’à la zone de recherche : cliquez dans sa partie vide pour saisir un chemin, faites-la glisser pour déplacer la fenêtre ou double-cliquez dessus pour agrandir la fenêtre. La zone de recherche s’agrandit pour afficher les textes longs au lieu de les tronquer et, lorsque le volet de visualisation est ouvert, l’espace qui la précède s’aligne sur le séparateur du volet. (#120)
- Les mises à jour se téléchargent désormais discrètement en arrière-plan et s’installent au prochain redémarrage d’Arke : lorsque vous le quittez, au redémarrage de Windows ou après une demi-heure en arrière-plan sans fenêtre ouverte. Au lieu d’une fenêtre contextuelle, l’entrée Paramètres de la barre latérale affiche « Redémarrer pour mettre à jour » ; aucune installation n’a lieu pendant la copie de fichiers et aucun téléchargement ne s’effectue sur une connexion limitée.
- Ajout d’une mise à l’échelle de l’interface (80% à 150%) dans Paramètres, sous Apparence, et possibilité de redimensionner la barre latérale en faisant glisser son bord droit (double-clic sur le bord pour réinitialiser). (#204)
- Ctrl+Shift+P ouvre une palette de commandes : recherchez une commande Arke par son nom, consultez son raccourci et appuyez sur Enter pour l’exécuter (la saisie de > dans la zone Ctrl+T fait de même). Paramètres comporte une nouvelle page Raccourcis clavier permettant d’attribuer votre propre touche à une commande, de l’échanger avec la commande qui l’utilise déjà et de réinitialiser un raccourci ou tous les raccourcis.
- Les menus s’ouvrent désormais dans des fenêtres distinctes, comme les menus de Windows : menus contextuels et leurs sous-menus, menus des onglets, de la barre latérale et de l’historique, menu d’édition des zones de texte, menu des dossiers de la barre d’adresse, menu de la Corbeille et listes déroulantes de Paramètres. Près du bord de la fenêtre, ils ne sont plus comprimés et peuvent s’étendre au-delà, jusqu’au bord de l’écran ; un sous-menu qui ne tient pas à droite s’ouvre à gauche de son propre menu au lieu de se décaler au-delà de tous les menus ouverts.
- La fenêtre Propriétés est désormais une large fenêtre propre à Arke (Alt+Enter, ou Propriétés dans les menus) : une image ou une icône avec des actions rapides en haut, et deux colonnes de cartes pour les informations générales, les dates et heures, les attributs et la sécurité (déblocage, SHA-256 à la demande) ; pour les dossiers, les lecteurs et les sélections de plusieurs éléments, une barre indique la répartition de l’espace. Les fenêtres étroites passent à une seule colonne. Tout est appliqué instantanément et un bouton ouvre les Propriétés de Windows pour les autres options.
- Faites glisser un onglet hors de la liste ou de la barre d’onglets pour l’ouvrir dans une nouvelle fenêtre à l’endroit où vous le déposez, avec sa vue fractionnée et son historique de navigation arrière/avant ; déposez-le sur une autre fenêtre Arke pour l’y déplacer. Cela fonctionne aussi avec le mode fenêtre unique activé.
- Faites glisser des fichiers et des dossiers sur un onglet, dans la barre latérale ou la barre d’onglets : l’onglet passe au premier plan après un court survol et, en les déposant dessus, vous les déplacez ou les copiez dans son dossier, avec les mêmes touches et le même libellé de dépôt que lors d’un dépôt sur un dossier. (#32)
- Les dossiers peuvent désormais être ajoutés aux favoris de la barre latérale : « Ajouter aux favoris » dans le menu contextuel d’un dossier ou d’un onglet (les vignettes d’abord, puis la liste ci-dessous), ou en faisant glisser un onglet, ou un dossier depuis Arke ou l’Explorateur de fichiers, sur les vignettes ou la liste, où un repère indique son emplacement. La liste sous les vignettes s’appelle désormais Favoris, et « Épingler » est réservé aux onglets.
- Nouvelle barre supérieure : la zone de recherche est centrée dans la ligne de titre et effectue la recherche dans le volet actif ; chaque volet possède sa propre ligne avec Dossier parent, sa barre d’adresse, son filtre et ses boutons d’affichage. La vue fractionnée conserve un filtre distinct pour chaque côté, affiché de ce côté sous forme de pastille pleine, et dans un volet étroit, les boutons de la sélection se regroupent dans un menu « ⋯ ». Avec les onglets en haut, la ligne de titre reste au-dessus et les onglets se placent dessous, comme dans VS Code. (#216)

### Corrections

- Le volet actif de la vue fractionnée est signalé par un fin contour de la couleur d’accentuation au lieu d’une teinte, la ligne du volet ne répète plus la requête du filtre et une zone de recherche étroite affiche un texte d’espace réservé abrégé.
- Le tri par Type suit désormais le nom de type affiché dans la colonne, comme dans l’Explorateur de fichiers, au lieu de l’extension. Les types pour lesquels Arke n’a pas de nom affichent celui que Windows leur attribue (par exemple « AutoCAD Drawing »). Les fichiers dont l’icône associée est le fichier lui-même l’utilisent désormais.
- Pendant le chargement de la vignette d’aperçu d’une vidéo, le volet de visualisation et Quick Look affichent désormais le même espace réservé d’image pulsant que pour les images, au lieu de barres évoquant du texte.
- Le titre de la fenêtre suit désormais l’onglet actif : le retour à un onglet ne laisse plus le nom du dossier de l’autre onglet dans le titre et la barre des tâches.
- Le tri par taille ne réorganise plus la liste en continu pendant le calcul de la taille des dossiers : les lignes restent en place et la liste n’est réorganisée qu’une fois, lorsque toutes les tailles sont connues.
- Les paramètres ne sont plus réinitialisés aux valeurs par défaut lorsque le fichier de paramètres est lu lentement (par exemple `%APPDATA%` sur un lecteur réseau) et qu’un dossier a été ouvert entre-temps. Les fenêtres ouvertes sur un second écran s’y rouvrent au lieu de réapparaître sur l’écran principal.
- L’ouverture d’un espace de travail enregistré ne crée plus de second exemplaire d’un onglet épinglé lorsque le dossier est écrit différemment (casse différente ou barre oblique inverse finale).
- Le paramètre « Ouvrir les dossiers dans Arke » indique désormais qu’il permet aussi à la commande « Afficher dans le dossier » d’autres programmes (navigateurs, éditeurs) d’ouvrir Arke. (#215)
- Les zones de texte fonctionnent désormais mot par mot avec Ctrl : Ctrl+Left/Right déplace le curseur, Ctrl+Shift+Left/Right sélectionne, Ctrl+Backspace/Delete efface et Shift+Home/End sélectionne jusqu’à l’une ou l’autre extrémité. Dans un chemin, chaque nom de dossier est traité comme un mot. (#219)
- Le contour de la vignette du dossier actif dans la barre latérale n’est plus tronqué au bord. (#220)
- L’extraction d’une archive interrompue en cours de route ne laisse plus de copie endommagée du fichier sur lequel elle s’est arrêtée. Sous Windows 10, cela se produisait avec des archives RAR que le lecteur intégré de Windows ne peut pas entièrement décoder ; Arke le signale désormais. L’annulation d’une extraction supprime également le fichier en cours d’écriture. (#229)
- Dans Paramètres › Apparence, la mise à l’échelle de l’interface et la densité de la liste sont désormais deux lignes nommées dans leur carte, au lieu de deux listes déroulantes sans nom côte à côte. (#230)
- Avec les onglets en haut, lorsque les onglets ne tiennent pas tous, ils défilent désormais horizontalement (également avec la molette de la souris) et l’onglet actif est amené dans la zone visible, au lieu que les derniers soient tronqués et inaccessibles.

## 0.6.2 (2026-11-18)

### Corrections

- Les fichiers de types pour lesquels Arke n’a pas d’icône propre, comme les dessins de CAO (.dwg), affichent l’icône du programme qui leur est associé, comme dans l’Explorateur de fichiers, y compris sur les partages réseau
- Les lecteurs réseau mappés sont nommés comme dans l’Explorateur de fichiers : « share (\\server) » ou votre propre libellé, au lieu de tous porter le nom « Lecteur réseau ».
- L’icône du bouton des opérations sur les fichiers a été remplacée par une icône d’historique afin de ne plus ressembler à une coche en attente
- Ouvrir avec… ouvre désormais la même boîte de dialogue Choisir une autre application que l’Explorateur de fichiers ; vous pouvez donc choisir Toujours pour continuer à utiliser cette application pour ce type de fichier
- Un nom de dossier trop long pour la barre d’adresse est tronqué avec des points de suspension au lieu de déborder sur la barre de titre voisine
- Les fichiers glissés d’un dossier vers des applications de conversation comme WeChat comportent les mêmes données de shell que lors d’un glisser depuis l’Explorateur de fichiers : le dossier et ses éléments, au lieu de chemins complets sous le Bureau
- Paramètres propose désormais « Espace ouvre QuickLook » dès que QuickLook est en cours d’exécution, y compris pour les copies portables et Microsoft Store, et détecte QuickLook lorsqu’il est installé dans un dossier choisi lors de l’installation
- Faire glisser un fichier hors d’une fenêtre Arke située derrière un autre programme ne ramène plus Arke au premier plan : une fenêtre Arke agrandie ne masque donc plus la fenêtre de conversation dans laquelle le fichier est déposé ; comme dans l’Explorateur de fichiers, Arke passe au premier plan lorsque vous cliquez dedans
- Les images ouvertes depuis Arke dans l’application Photos permettent d’atteindre l’image précédente ou suivante du dossier avec les flèches, selon l’ordre de tri d’Arke, comme lorsqu’elles sont ouvertes depuis l’Explorateur de fichiers

## 0.6.1 (2026-11-18)

### Corrections

- Une commande épinglée en haut du menu contextuel depuis « Afficher plus d’options » s’affiche désormais immédiatement au lieu d’attendre chaque extension du menu Windows : son extension est lue séparément. Le premier menu ouvert après l’épinglage identifie l’extension concernée. Le temps d’exécution de chaque extension est consigné dans le journal afin de repérer celle qui est lente. (#129)
- Le processus d’arrière-plan qui lit le menu contextuel de Windows est remplacé après 100 menus, afin que les threads laissés à chaque menu par certaines extensions Windows (Dossiers de travail) ne s’accumulent plus lorsqu’Arke fonctionne pendant des jours.
- Les lecteurs réseau mappés que Windows n’avait pas reconnectés après un redémarrage s’ouvrent de nouveau, comme dans l’Explorateur de fichiers
- Lorsque l’option Ouvrir les nouvelles fenêtres sur est réglée sur Derniers onglets, une fenêtre ouverte alors qu’Arke est déjà lancé s’ouvre sur Accueil au lieu du dossier utilisateur (#178)
- Le pic de consommation mémoire lors de la création de l’index de recherche est réduit, et la mémoire réservée aux modifications est libérée une fois celles-ci intégrées à l’index
- La recherche de mises à jour fonctionne lorsque de nombreuses personnes partagent une même adresse (école, bureau, café) : lorsque le quota de l’API de GitHub est épuisé, Arke lit le flux de la page des versions à la place (#183)
- Les commandes que les applications ajoutent uniquement au menu de la zone vide d’un dossier, comme « Search Everything... » d’Everything, s’exécutent de nouveau au lieu d’indiquer qu’aucune application n’est associée (#184)

## 0.6.0 (2026-11-17)

### Nouvelles fonctionnalités

- La barre latérale se réduit à une colonne étroite d’icônes avec Ctrl+B ou le bouton situé en haut : Accueil, accès rapide, les dossiers épinglés, la Corbeille et l’Étagère, les lecteurs (C:, D:...), Précédent et Suivant, les onglets verticaux et Paramètres restent accessibles en un clic, avec leur nom au survol. Le survol de la colonne ouvre la barre latérale complète par-dessus le contenu jusqu’à ce que le pointeur s’en éloigne ; un clic droit sur la colonne désactive ce comportement. Arke mémorise l’état dans lequel vous l’avez laissée. (#91) (#122)
- Un nouveau clic sur le nom de l’élément sélectionné (et non un double-clic) permet de le renommer, comme dans l’Explorateur de fichiers. (#89)
- Les vidéos affichent une image comme miniature dans les affichages sous forme d’icônes, exactement la même que dans l’Explorateur de fichiers (elle provient de Windows, la prise en charge des formats est donc identique). Elle est générée dans un processus d’arrière-plan distinct : une vidéo endommagée ou un codec défaillant ne peut donc ni ralentir ni faire planter Arke. (#36)
- Les miniatures sont stockées sous une forme compacte et compressée, en mémoire comme sur le disque : les images d’un dossier déjà consulté s’affichent instantanément, même après un redémarrage d’Arke, et le retour aux images précédentes ne provoque aucun scintillement. Les grands dossiers consomment beaucoup moins de mémoire : faire défiler 3,000 images ne demande plus qu’environ la moitié de la mémoire nécessaire auparavant. Paramètres › Fichiers et dossiers affiche la taille du cache à côté de l’option Afficher les miniatures, avec un bouton pour le vider. (#95)
- Le volet de visualisation affiche en entier le nom, le type et les dates d’un fichier, en les faisant passer à la ligne dans un volet étroit au lieu de les tronquer, et affiche également sa taille et sa date de création. Dans Quick Look (Space), un nom trop long pour la barre de titre s’affiche en entier au survol.
- Dans Quick Look (Space), Ctrl+molette (ou Ctrl+= et Ctrl+-, Ctrl+0 pour 100%) agrandit ou réduit le texte, les documents Markdown, les documents Word, les feuilles de calcul, les diapositives, le contenu des archives et des dossiers et les pages PDF ; le zoom est conservé lors du passage d’un élément à l’autre. Dans un PDF ou une présentation, la molette change de page, en faisant d’abord défiler une page agrandie jusqu’à son extrémité. Pour les images, la molette sert toujours à zoomer.
- Si QuickLook est installé, Paramètres propose « Space ouvre QuickLook » à côté de l’interrupteur du volet de visualisation : Space affiche alors un aperçu de l’élément dans QuickLook au lieu de l’aperçu rapide d’Arke, et un nouvel appui sur Space le ferme.
- Les colonnes du mode Colonnes peuvent être redimensionnées : faites glisser le séparateur sur le bord droit d’une colonne ou double-cliquez dessus pour ajuster la colonne au nom le plus long. Les largeurs sont mémorisées pour chaque dossier, et les noms tronqués par une colonne étroite s’affichent en entier au survol
- Le volet de visualisation permet de faire défiler toutes les pages d’un PDF et liste chaque diapositive d’un fichier PowerPoint, et pas seulement la première
- Dans un onglet divisé, le menu contextuel des fichiers et dossiers contient « Copier vers l’autre volet » (Alt+C) et « Déplacer vers l’autre volet » (Alt+M).

### Corrections

- Dans Signaler un problème, le texte du rapport défile avec la molette de la souris avant la page et affiche une barre de défilement
- Les colonnes du mode Détails s’affichent de nouveau entièrement à côté du volet de visualisation : la colonne Nom se rétrécit pour laisser de la place aux autres colonnes, et la dernière colonne n’est plus coupée au bord du volet de visualisation
- Faire glisser des fichiers vers une fenêtre située au-dessus d’Arke, comme la barre d’outils d’un lanceur ou une fenêtre toujours au premier plan, les y dépose désormais au lieu de les déplacer dans le dossier d’Arke situé dessous. (#128)
- La recherche dans un emplacement réseau ne parcourt plus les dossiers de snapshots, de corbeille et de miniatures d’un NAS (comme `#snapshot`, `#recycle` et `@eaDir` chez Synology) et s’arrête à 2 millions d’éléments. Sur un partage avec des snapshots, l’indexation pouvait durer des heures, en maintenant un cœur du processeur occupé et en faisant augmenter la mémoire consommée par Arke.
- Arke reste discret lorsqu’aucun changement ne se produit : inactif, réduit ou présent uniquement dans la zone de notification, il ne se redessine plus à chaque actualisation de l’affichage (il se réveillait auparavant plus de mille fois par seconde). Sans fenêtre ouverte, il libère aussi la mémoire consacrée aux miniatures et s’exécute avec une priorité d’arrière-plan, et le tracé de l’anneau de progression des opérations sur les fichiers demande moins de ressources.
- L’envoi simultané de milliers de fichiers distincts vers la Corbeille est beaucoup plus rapide, et Annuler permet désormais de l’interrompre.
- La reconstruction de l’index de recherche est également mise en pause par l’économiseur d’énergie de Windows, même sur secteur, et réagit à son activation comme à sa désactivation.
- Les miniatures des photos volumineuses consomment beaucoup moins de mémoire : les JPEG sont décodés à une taille réduite et les grandes images sont décodées une par une.
- Le processus auxiliaire de Plus d’options ne se réveille plus 33 fois par seconde au repos.
- La recherche dans Ce PC n’indexe plus une seconde fois un lecteur subst ou une deuxième lettre désignant le même lecteur.
- Lorsque de nombreux fichiers sont modifiés, l’index de recherche intègre les changements au lieu de relire tout le lecteur, ce qui, sur un lecteur très sollicité, prenait auparavant des dizaines de secondes environ toutes les heures. Le journal indique désormais pourquoi chaque reconstruction complète est effectuée.
- L’index de recherche enregistre sa progression moins souvent, ce qui réduit ses écritures sur le disque à environ un quart sur les lecteurs très sollicités.
- Le service d’indexation en arrière-plan attend les modifications au lieu de vérifier toutes les 300 ms, et s’exécute en mode d’efficacité avec une priorité mémoire faible.
- La saisie dans la recherche de Ce PC ne démarre plus un thread par cœur de processeur à chaque frappe, et une requête remplacée pendant la saisie s’arrête au lieu d’aller jusqu’au bout.
- Les dossiers qui reçoivent des milliers de nouveaux fichiers à la fois, comme lors de l’extraction d’une archive, les affichent désormais au lieu de conserver l’ancienne liste
- Le calcul de la taille des dossiers sollicite beaucoup moins le processeur : seuls les dossiers affichés à l’écran sont mesurés, les résultats récents sont réutilisés lorsque vous revenez en arrière ou ouvrez un sous-dossier, et deux dossiers au maximum sont mesurés simultanément
- Les onglets ouverts ne se réveillent plus 20 fois par seconde chacun pour surveiller leur dossier
- Les grands dossiers gèrent de nombreuses modifications simultanées sans lister de nouveau tout leur contenu
- Paramètres › Recherche ne propose plus la taille du journal des modifications : Windows peut agrandir le journal d’un lecteur, mais ne peut plus jamais le réduire, et Arke n’a pas besoin d’un journal plus grand. Si vous en avez agrandi un, docs/change-journal.md explique comment revenir en arrière. (#150)
- Dans Paramètres › Recherche, la molette de la souris fait désormais défiler la page lorsque le pointeur se trouve sur les sections grisées affichées lorsque la recherche sur tout le PC est désactivée.
- La recherche ne trouve plus les fichiers d’un dossier supprimé puis recréé, ou remplacé par un autre dossier du même nom (comme le font les outils de compilation et les outils de mise à jour des applications).
- La recherche ne passe plus à côté de modifications lorsque la surveillance des dossiers déborde peu après une reconstruction, ou lorsque le service de recherche perd sa position pendant la mise à jour de l’index : une reconstruction s’ensuit désormais au lieu d’être ignorée. Lorsque le journal des modifications est supprimé à répétition (certains outils de nettoyage le font), les reconstructions sont de plus en plus espacées.
- Lorsque le service de recherche a été installé par une version antérieure d’Arke, Paramètres › Recherche propose de le mettre à jour : les mises à jour d’Arke ne remplacent pas la copie propre au service, qui continuait donc d’exécuter l’ancienne version.
- Dans une fenêtre basse, le volet de visualisation donne moins de hauteur à l’aperçu afin que le nom et les détails du fichier situés dessous restent dans la fenêtre au lieu d’être coupés en bas.
- En remontant jusqu’à un dossier trié par taille, le dossier d’où vous venez reste à sa place pendant le recalcul de sa taille, au lieu d’être déplacé à la fin. (#161)
- La mise à jour du service de recherche depuis les Paramètres n’échoue plus avec le message « fichier en cours d’utilisation » pendant l’exécution du service.
- La barre latérale coulisse lors de sa réduction ou de son développement avec Ctrl+B, et une ligne coupée en bas des emplacements ou des onglets de la barre latérale est estompée pour indiquer qu’il y a d’autres éléments en dessous.
- Finitions des nouvelles fonctionnalités 0.6 : la barre latérale ouverte par-dessus le contenu coulisse à l’ouverture et s’estompe à la fermeture, et reste ouverte si le pointeur revient directement ; un geste vif vers le coin supérieur droit d’une fenêtre agrandie met en surbrillance le bouton Fermer ; les vidéos affichent une image dans le volet de visualisation et dans Quick Look ; dans une fenêtre basse, les pages d’un PDF s’adaptent à l’aperçu et ses détails disposent d’une barre de défilement ; les pages PDF en cours de rendu sont animées d’une pulsation ; la colonne parente du mode Colonnes n’évince plus la colonne active dans une fenêtre plus petite ; et la ligne « plus d’éléments » suit le zoom de Quick Look.
- Le déplacement d’éléments vers la Corbeille n’affiche plus un nombre d’éléments traités supérieur à la sélection. Lorsqu’un dossier contenait un fichier en cours d’utilisation ou que Windows demandait sa suppression définitive, le compteur pouvait dépasser le nombre d’éléments sélectionnés.
- L’ouverture de nombreux onglets verticaux ne comprime plus les emplacements de la barre latérale (Ce PC, Réseau) : la liste des onglets se réduit d’abord, jusqu’à n’en afficher que trois, puis devient défilante. Les emplacements ne rétrécissent à leur tour que lorsque la fenêtre est trop basse pour cela.
- Lors de la réduction ou du développement de la barre latérale, un fondu enchaîné s’effectue entre la barre latérale complète et la colonne d’icônes pendant qu’elle coulisse, au lieu de basculer de l’une à l’autre à la fin.
- Les lecteurs de disquettes (A: et lecteurs de disquettes USB) sont répertoriés sous Ce PC et dans Accueil comme dans l’Explorateur de fichiers, qu’un disque soit inséré ou non, et ne sont jamais lus uniquement pour afficher la liste. Les lecteurs amovibles ignorés faute de disque sont désormais mentionnés dans le journal. (#125)
- Les fichiers glissés depuis 7-Zip, NanaZip et d’autres gestionnaires d’archives sont désormais bien reçus : Arke les redemande à la source au moment du dépôt, lorsque ce type d’application les extrait, et les récupère avant que celle-ci ne supprime ses copies temporaires. (#168)
- L’aperçu d’une archive place chaque dossier juste avant son contenu, les dossiers avant les fichiers et les noms dans l’ordre, comme l’Explorateur de fichiers ; les dossiers qu’une archive mentionne uniquement dans des chemins sont également répertoriés.
- Lorsque la fenêtre est agrandie, le coin supérieur droit de l’écran et le bord supérieur situé au-dessus des boutons de la fenêtre réagissent désormais comme ces boutons : il suffit donc d’amener vivement la souris dans le coin et de cliquer pour fermer Arke, comme dans les autres applications Windows.
- Les menus contextuels et leurs sous-menus s’ouvrent plus rapidement : un bref fondu sur place remplace le coulissement à l’ouverture.

## 0.5.2 (2026-11-16)

### Corrections

- Consommation de mémoire nettement réduite avec les circuits graphiques intégrés : une fenêtre agrandie ne conserve plus environ 70 Mo de tampons de dessin dont elle a rarement besoin.
- Ce PC répertorie les dossiers cloud comme le volet de navigation de l’Explorateur de fichiers : un fournisseur qui enregistre une racine de synchronisation pour chaque dossier synchronisé (comme Nutstore) n’affiche que le dossier qu’il y épingle. (#93)
- La fermeture de Paramètres, d’Accueil ou d’une autre page ouverte dans son propre onglet ramène à l’onglet d’où elle a été ouverte, et non à l’onglet voisin.
- Un menu de filtre du volet de recherche (Type, Taille, Date de modification) se ferme désormais lorsque vous cliquez n’importe où en dehors, y compris dans une zone vide du volet.
- Les fichiers glissés hors d’Arke comportent désormais la même liste d’éléments que les glissements de l’Explorateur de fichiers : les applications qui ne lisent que celle-ci (comme les raccourcis sur les barres d’outils de lanceurs) les reçoivent donc. (#109)
- Un menu contextuel ou un sous-menu (comme Plus d’options) plus haut que la fenêtre n’est plus tronqué : il reste dans la fenêtre et défile, et les touches fléchées font défiler jusqu’à l’élément en surbrillance. (#114)
- Signaler un problème ouvre le formulaire de bogue de GitHub avec votre version, le numéro de build de Windows, vos paramètres et les dernières lignes du journal déjà renseignés : vous n’avez donc rien à coller. Un nouveau bouton Afficher le fichier journal ouvre le journal lui-même.
- Arke s’ouvre désormais toujours à l’emplacement indiqué par Paramètres › Démarrage (Accueil, dernier emplacement ou derniers onglets). Lancé sans dossier, il pouvait rester sur le dossier utilisateur lorsque ses paramètres étaient lus plus ou moins rapidement que d’habitude. (#116)

## 0.5.1 (2026-11-16)

### Corrections

- Ctrl+W sur le dernier onglet ferme la fenêtre, comme dans l’Explorateur de fichiers, au lieu d’afficher d’abord Accueil. Une fenêtre fermée alors qu’Accueil est ouvert rouvre sur Accueil lorsque ses onglets sont restaurés. (#98)
- Après qu’Arke s’est mis à jour, il rouvre les onglets que vous aviez ouverts.
- Dans Accueil, Paramètres, la Corbeille et Nouveautés, Ctrl+K, Ctrl+F, Ctrl+Shift+F, Ctrl+L, Alt+Up et Alt+Left/Right fonctionnent : la page laisse la place (un onglet ouvert uniquement pour elle se ferme) et le raccourci agit sur le dossier. (#77)
- Appuyer sur Entrée sur un dossier dans les résultats de recherche l’ouvre avec le curseur dans la liste, au lieu de laisser le focus dans la zone de recherche, avec ses options ouvertes. (#76)
- Un nom de fichier long n’élargit plus excessivement le menu contextuel : les commandes Compresser vers et Extraire vers le tronquent au milieu tout en conservant l’extension. (#87)
- Le panneau des options de recherche est plus ordonné : tous les éléments sont alignés sur un même bord, les sections d’étendue et de filtres sont espacées, et l’option Rechercher dans le contenu des fichiers est estompée, clairement désactivée lorsqu’elle ne peut pas être utilisée.
- Lorsqu’Accueil ou Paramètres est ouvert, la barre latérale ne marque plus également le dossier sous-jacent comme emplacement actuel, et cliquer sur ce dossier dans la barre latérale l’ouvre désormais. (#98)

## 0.5.0 (2026-11-15)

### Nouvelles fonctionnalités

- Les aperçus Markdown ressemblent désormais à un README sur GitHub : gras, italique, code et liens (Ctrl+click pour ouvrir), titres, listes imbriquées et listes de tâches, citations, tableaux et blocs de code en surbrillance. Dans Quick Look, les documents Markdown et Word sont présentés sur une page. Le volet de visualisation affiche le type et la taille de l’élément sous son nom, des boutons pour l’ouvrir, choisir l’application, copier son chemin et afficher ses propriétés, ainsi que ses autres détails en dessous, chaque détail étant accompagné d’une icône ; les emplacements longs passent à la ligne. Les info-bulles sont plus discrètes.
- Le thème sombre est plus apaisant : arrière-plan presque noir et texte plus doux, également avec Mica activé. Les lignes sélectionnées ressortent de la même façon quelle que soit la couleur d’accentuation.
- Balayez vers la gauche ou la droite avec deux doigts sur un pavé tactile de précision pour reculer et avancer, comme dans un navigateur. L’inclinaison latérale de la molette de la souris n’a aucun effet, et Paramètres › Fichiers et dossiers permet de désactiver cette navigation. (#70)
- Paramètres › Apparence › Thème propose Gris foncé, le thème sombre d’Arke 0.4, à côté du nouveau thème Sombre, presque noir.

### Corrections

- Cliquer dans la zone de renommage déplace désormais le curseur au lieu de mettre fin au renommage, et un double-clic à cet endroit n’ouvre plus le fichier. (#69)
- Les aperçus de texte et de CSV ne sont plus vides lorsque le fichier utilise un CR seul pour les sauts de ligne (comme les anciennes exportations Excel pour Mac) ou contient des sauts de page, des tabulations verticales ou des caractères NEL. Ces caractères provoquent désormais un passage à la ligne.
- Refuser l’invite d’approbation de Windows lors de la mise à jour d’Arke installé pour tous les utilisateurs ne ferme plus Arke. Il reste ouvert, la notification de mise à jour indique que celle-ci n’a pas été effectuée et propose Réessayer, et Paramètres › À propos affiche « Non mis à jour ».
- Win+E ouvre désormais Arke de la même façon que son lancement, en respectant le réglage « Les nouvelles fenêtres s’ouvrent sur » (vos derniers onglets lorsqu’il est défini sur ceux-ci), au lieu d’ouvrir systématiquement Accueil. (#73)
- Correction d’un plantage rare : si le texte d’une zone changeait pendant que vous y effectuiez une sélection à la souris (par exemple lorsque Tab complétait la barre de chemin pendant un glissement), la touche suivante pouvait fermer Arke.
- Les aperçus Markdown ne sont plus vides pour les fichiers enregistrés avec des sauts de ligne CR seuls, et un paragraphe contenant des sauts de page ne disparaît plus.
- La recherche sur tout le PC classe dans un ordre fixe les fichiers ajoutés depuis l’indexation lorsque leur pertinence est identique, afin que les mêmes résultats restent en tête.
- Dans une fenêtre basse, la liste des onglets verticaux ne disparaît plus sous les emplacements de la barre latérale : les deux parties défilent indépendamment et au moins trois onglets restent visibles.
- Le retour arrière depuis un dossier ouvert à partir d’Accueil ramène désormais à Accueil, comme dans un navigateur, et le retour arrière sur Accueil affiche le dossier à partir duquel celui-ci a été ouvert. (#70)
- La suppression d’une copie d’Arke alors qu’une autre est installée ou en cours d’exécution (par exemple une copie portable à côté d’une version installée) ne supprime désormais que cette copie. Le service de recherche, les paramètres, les mots de passe enregistrés, l’index et la gestion des dossiers de l’autre copie sont conservés, et l’autre copie continue de fonctionner.

## 0.4.0 (2026-11-14)

### Nouvelles fonctionnalités

- Après une mise à jour, Arke ouvre une seule fois un onglet Nouveautés, dans votre langue, et Paramètres › À propos permet de le rouvrir ; une mise à jour détectée donne lieu à une notification avec ses notes de version et un bouton Télécharger, le menu de la zone de notification la propose, et Arke revérifie toutes les heures tant qu’il continue de fonctionner
- Ctrl+K recherche dans tout l’ordinateur, comme Ctrl+F dans ce dossier et Ctrl+Shift+F dans ses sous-dossiers
- Arke dispose désormais d’un programme d’installation : arke-<version>-setup.exe l’installe pour votre compte sans autorisation d’administrateur (ou pour tous les utilisateurs), l’ajoute au menu Démarrer et à Paramètres › Applications, et les mises à jour s’effectuent via celui-ci. (#56)

### Corrections

- Signaler un problème indique aussi qui gère actuellement les dossiers et Win+E (Arke, l’Explorateur de fichiers ou un autre programme), afin de comprendre pourquoi Win+E ouvre l’Explorateur de fichiers sur certains PC (#34)
- La carte de premier lancement reste dans le coin inférieur droit au lieu de masquer la barre latérale lorsque les animations sont activées
- Le changement de canal de mise à jour dans Paramètres lance désormais immédiatement la vérification de ce canal, au lieu d’afficher le résultat de l’ancien canal jusqu’à la prochaine vérification.
- Win+E ouvre de nouveau Arke sur les PC où Windows envoie désormais cette commande directement à l’Explorateur de fichiers : tant qu’Arke s’exécute en arrière-plan, il intercepte Win+E au moyen d’un hook clavier qui ne réagit à E que lorsqu’une touche Windows est enfoncée. (#34)
- Quitter Arke ne laisse plus son processus auxiliaire de menu contextuel s’exécuter pendant 20 secondes supplémentaires, et arke --quit attend désormais qu’Arke se soit fermé.
- Lorsqu’un logiciel antivirus empêche la nouvelle version de démarrer après une mise à jour, Arke restaure désormais la version précédente et le signale, au lieu de laisser un exe qui ne peut pas se lancer.
- La compilation sous Linux ou macOS s’arrête désormais immédiatement avec un message clair « Windows uniquement pour l’instant » au lieu d’une erreur proc-macro. (#57)

## 0.3.0 (2026-11-13)

### Nouvelles fonctionnalités

- Les commandes Précédent et Suivant passent d’un onglet à l’autre dans l’ordre de votre navigation : une fois qu’un onglet est revenu à son premier dossier, Précédent ramène à l’onglet d’où vous venez ; un paramètre les limite à l’onglet actif
- Corbeille rapide : sur les lecteurs locaux, un dossier est envoyé instantanément à la Corbeille (20,000 fichiers en environ 0.25 s au lieu de 40 s) et sa restauration fonctionne comme d’habitude ; tous les autres cas sont confiés à Windows, et la fonction peut être désactivée dans les paramètres

### Corrections

- Les boutons Précédent et Suivant de la souris fonctionnent partout dans la fenêtre, et pas seulement au-dessus de la liste de fichiers
- La remontée ou le retour en arrière sélectionne également le dossier d’où vous venez lorsque son nom diffère par la casse ou que vous revenez de plusieurs niveaux en arrière
- Renommer dans les affichages en icônes affiche de nouveau le nom au lieu d’une fine bande vide

## 0.2.0 (2026-11-13)

### Nouvelles fonctionnalités

- Les dossiers ouverts depuis d’autres applications s’ouvrent dans un onglet de la dernière fenêtre utilisée, avec un paramètre pour continuer à ouvrir de nouvelles fenêtres
- Win+E et l’icône de l’Explorateur de fichiers continuent d’ouvrir l’Explorateur de fichiers, sauf si vous activez la nouvelle option « Win+E et l’icône de l’Explorateur de fichiers ouvrent aussi Arke »

### Corrections

- Un texte long dans une zone de texte défile pour garder le curseur d’insertion visible au lieu de dépasser du bord
- L’Explorateur de fichiers lancé depuis la barre des tâches ou le menu Démarrer n’est plus redirigé vers Arke par « Ouvrir les dossiers dans Arke »
- « Afficher dans le dossier » depuis Edge, Chrome et VS Code sélectionne l’élément au lieu de se bloquer pendant 20 secondes, même dans un dossier déjà ouvert
- Un clic sur l’icône de la zone de notification ramène la fenêtre ouverte au premier plan au lieu d’en ouvrir une autre
- La fermeture du dernier onglet laisse la fenêtre ouverte sur Accueil ; la fermeture d’Accueil ferme ensuite la fenêtre
- La désactivation de « Ouvrir les dossiers dans Arke » annule complètement l’enregistrement d’un exe de version (arke-<version>.exe) ; auparavant, ses valeurs restaient en place et étaient attribuées à un autre programme

## 0.1.1 (2026-11-12)

### Corrections

- La modification de la taille du journal des modifications NTFS n’échoue plus avec le code de sortie 1
- Les exe de version sont accompagnés d’une attestation de provenance de build : vérifiez-la avec `gh attestation verify`

## 0.1.0

Première version publique.

- **Ne se fige jamais.** L’affichage, le tri, les miniatures, le calcul de la taille des dossiers, la recherche et les opérations sur les fichiers s’exécutent hors du thread de l’interface utilisateur, de sorte que les partages réseau lents et les dossiers de 100,000 fichiers restent fluides.
- **Recherchez partout au fur et à mesure de la saisie** : dans ce dossier, ses sous-dossiers ou l’ordinateur entier, à partir d’un index NTFS créé en quelques secondes (service d’arrière-plan facultatif), avec des filtres par type, taille et date et une recherche dans les fichiers, y compris les PDF et les documents Office.
- **Plusieurs dossiers à la fois** : onglets verticaux épinglables et enregistrables comme espaces de travail, vue fractionnée avec navigation synchronisée et comparaison de dossiers, dossiers à ouverture automatique et étagère.
- **Vues et aperçus** : Détails (avec des dossiers qui se développent sur place), icônes de toutes tailles et colonnes ; un volet d’aperçu redimensionnable et Quick Look pour les images, les PDF, Word, Excel, PowerPoint, le code, le Markdown et les archives.
- **Fichiers** : le moteur de copie de Windows avec annulation et rétablissement, une file d’attente par lecteur, renommage par lot et archives (zip, 7z, tar, RAR). Une suppression qui échoue indique le nom du fichier et du programme qui le verrouille, avec Réessayer, et le reste de la sélection est tout de même traité.
- **Emplacements** : partages réseau à échec rapide, OneDrive et autres dossiers cloud avec état de synchronisation.
- **Suppression propre** : raccourci facultatif dans le menu Démarrer ; Paramètres › À propos › Supprimer Arke de ce PC (ou `arke --uninstall`) retire le service de recherche, les raccourcis, les mots de passe enregistrés, la liste de raccourcis, les données d’Arke et l’exe.
- **Signaler un problème** masque votre compte, le dossier de profil, les noms de l’ordinateur et des serveurs (et par défaut les noms de fichiers), et affiche le texte exact avant qu’il ne soit copié ou enregistré.
- Thèmes clair et sombre, couleurs d’accentuation, prise en charge des lecteurs d’écran, anglais, chinois simplifié et traditionnel, x64 et ARM64. Aucune télémétrie, un seul exe et, hormis le service de recherche facultatif, aucune écriture dans le Registre sauf si vous activez « Ouvrir les dossiers dans Arke ».

Fonctionnalités expérimentales de cette version (testées avec des tests automatisés et des serveurs de test locaux, pas encore largement utilisées en conditions réelles ; les retours dans les issues sont les bienvenus) :

- Ouverture des dossiers dans Arke au lieu de l’Explorateur de fichiers (Paramètres › Démarrage)
- Emplacements SFTP et WebDAV
- Badges cloud « Synchronisation en cours » et « non synchronisé »
- Délégation des copies et des déplacements à TeraCopy
- Libération d’un lecteur lorsqu’une autre application l’éjecte
- Version ARM64 (cross-compilée, pas encore testée sur du matériel ARM réel)
