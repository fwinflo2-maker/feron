# Parcourt une fenêtre de Feron UI comme le fait un lecteur d'écran, par le
# client UI Automation de Windows, et agit dessus.
#     powershell -File lecteur.ps1 chemin\vers\feron.exe
param([string]$Feron)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$A = [Windows.Automation.AutomationElement]
$fautes = 0
function Test-Egal($quoi, $lu, $attendu) {
    if ("$lu" -ceq "$attendu") { "ok      $quoi" } else { $script:fautes++; "ÉCHEC   $quoi : « $lu », attendu « $attendu »" }
}
$fenetre = Join-Path $PSScriptRoot 'lecteur_fenetre.fe'
$p = Start-Process $Feron -ArgumentList "`"$fenetre`"" -PassThru -NoNewWindow
try {
    $racine = $null
    foreach ($i in 1..100) {
        Start-Sleep -Milliseconds 100
        $p.Refresh()
        if ($p.MainWindowHandle -ne 0) { $racine = $A::FromHandle($p.MainWindowHandle); break }
    }
    if (-not $racine) { throw 'la fenêtre ne s''ouvre pas' }
    function Get-Element($nom) {
        $c = New-Object Windows.Automation.PropertyCondition($A::NameProperty, $nom)
        $racine.FindFirst('Descendants', $c)
    }
    function Get-Bilan {
        $c = New-Object Windows.Automation.PropertyCondition($A::AutomationIdProperty, 'bilan')
        $racine.FindFirst('Descendants', $c).Current.Name
    }
    function Get-Motif($nom, $motif) { (Get-Element $nom).GetCurrentPattern($motif::Pattern) }
    # Une question de plus laisse à la fenêtre le temps de se décrire.
    function Wait-Bilan($attendu) {
        foreach ($i in 1..30) { if ((Get-Bilan) -clike "*$attendu*") { return $true }; Start-Sleep -Milliseconds 50 }
        $false
    }
    $marcheur = [Windows.Automation.TreeWalker]::ControlViewWalker
    'Arbre lu :'
    function Show-Arbre($e, $n) {
        $k = $marcheur.GetFirstChild($e)
        while ($k) {
            "  {0}{1} « {2} »{3}" -f ('  ' * $n), ($k.Current.ControlType.ProgrammaticName -replace 'ControlType\.', ''), $k.Current.Name, $(if (-not $k.Current.IsEnabled) { ' (inactif)' })
            if ($k.Current.FrameworkId -eq 'Feron UI') { Show-Arbre $k ($n + 1) }
            $k = $marcheur.GetNextSibling($k)
        }
    }
    Show-Arbre $racine 0
    Test-Egal 'titre de la fenêtre' $racine.Current.Name 'Essai du lecteur'
    Test-Egal 'erreur lisible' ((Get-Element 'Écrivez votre nom') -ne $null) 'True'
    Test-Egal 'graphique décrit' (Get-Element 'Ventes').Current.HelpText 'lundi : 1 ; mardi : 2,5'
    (Get-Motif 'Nom complet' ([Windows.Automation.ValuePattern])).SetValue('Zoé Œuvrard')
    Test-Egal 'écrire dans un champ' (Wait-Bilan 'Reçu de Zoé Œuvrard') 'True'
    Test-Egal 'relire le champ' (Get-Motif 'Nom complet' ([Windows.Automation.ValuePattern])).Current.Value 'Zoé Œuvrard'
    (Get-Motif "J'accepte" ([Windows.Automation.TogglePattern])).Toggle()
    Test-Egal 'cocher' (Wait-Bilan ', vrai,') 'True'
    Test-Egal 'relire la case' (Get-Motif "J'accepte" ([Windows.Automation.TogglePattern])).Current.ToggleState 'On'
    $curseur = Get-Motif 'Note' ([Windows.Automation.RangeValuePattern])
    Test-Egal 'bornes du curseur' "$($curseur.Current.Minimum) $($curseur.Current.Maximum)" '0 10'
    $curseur.SetValue(8)
    Test-Egal 'régler le curseur' (Wait-Bilan 'note 8') 'True'
    (Get-Motif 'Envoyer' ([Windows.Automation.InvokePattern])).Invoke()
    Test-Egal 'appuyer sur un bouton' (Wait-Bilan '1 envoi') 'True'
    $refus = try { (Get-Motif 'Effacer' ([Windows.Automation.InvokePattern])).Invoke(); 'accepté' } catch { 'refusé' }
    Test-Egal 'bouton inactif' $refus 'refusé'
    (Get-Element 'Envoyer').SetFocus()
    Start-Sleep -Milliseconds 200
    Test-Egal 'focus' (Get-Element 'Envoyer').Current.HasKeyboardFocus 'True'
    $r = (Get-Element 'Envoyer').Current.BoundingRectangle
    $dessous = $A::FromPoint((New-Object Windows.Point(($r.X + $r.Width / 2), ($r.Y + $r.Height / 2))))
    if ($dessous.Current.ProcessId -eq $p.Id) { Test-Egal 'élément sous un point' $dessous.Current.Name 'Envoyer' } else { 'saute   élément sous un point : une autre fenêtre est devant' }
    (Get-Motif 'Détails' ([Windows.Automation.InvokePattern])).Invoke()
    foreach ($i in 1..30) { if (Get-Element 'Fermer') { break }; Start-Sleep -Milliseconds 50 }
    Test-Egal 'un dialogue cache le reste' ((Get-Element 'Envoyer') -eq $null) 'True'
    (Get-Element 'Fermer').GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
    Test-Egal 'fermer le dialogue' (Wait-Bilan 'Reçu') 'True'
    $racine.GetCurrentPattern([Windows.Automation.WindowPattern]::Pattern).Close()
    Test-Egal 'fin propre' ($p.WaitForExit(5000)) 'True'
} finally {
    if (-not $p.HasExited) { $p.Kill() }
}
"$fautes échec(s)"
exit $fautes
