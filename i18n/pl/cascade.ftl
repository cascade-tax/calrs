# Cascade's own strings, compiled in after main.ftl (src/i18n.rs). A message
# here with the same id as one in main.ftl replaces it, so main.ftl stays
# exactly as upstream ships it.

book-firm-label = Firma
book-firm-placeholder = Kowalski i Wspólnicy
event-types-duplicate-failed-title = Nie udało się zduplikować
troubleshoot-empty-team-only = Nie znaleziono osobistych ani zbiorowych typów wydarzeń. Zespołowe typy wydarzeń round-robin nie są tutaj obsługiwane.
error-title-not-found = Nie znaleziono
error-title-too-many-attempts = Zbyt wiele prób
email-footer-note = Automatyczne powiadomienie o rezerwacji. Zarządzaj swoimi rezerwacjami w panelu Cascade.
email-detail-firm = Firma:
admin-favicon-help = Wyświetlana na kartach przeglądarki i w zakładkach. Zalecane: kwadratowy PNG o rozmiarze co najmniej 32×32 piksele, maks. 512 KB. Bez niej wyświetlany jest znak Cascade.
source-form-subtitle-add = Podłącz kalendarz, aby Cascade mógł sprawdzać twoją dostępność, gdy goście rezerwują spotkania.
source-form-backend-published = Opublikowany kalendarz (ICS)
source-form-help-published = <strong>Opublikowany kalendarz lub kanał zajętości</strong>: wklej bezpośredni adres ICS w HTTPS, adres <code>webcal://</code> albo link subskrypcji z Outlooka.<br> Cascade szyfruje adres, używa go tylko do sprawdzania dostępności i nigdy nie zapisuje w kalendarzu. Każdy, kto zna oryginalny adres, może odczytać kanał, więc traktuj go jak hasło.
source-form-help-published-keep = Pozostaw puste, aby zachować obecny kanał
source-form-url-published = Opublikowany adres ICS
sources-read-only-notice = Tylko do odczytu. Cascade używa tego kalendarza do sprawdzania dostępności i nigdy nie zapisuje w nim rezerwacji.
microsoft-calendar-help = Połącz służbowe, szkolne lub osobiste konto Microsoft. Cascade tylko odczytuje kalendarze, aby sprawdzić dostępność, i nigdy w nich nie zapisuje. Konto może różnić się od tego, którym logujesz się do Cascade.
conflict-calendars-intro = Wybierz, które z twoich kalendarzy decydują o twojej dostępności dla { $event } ({ $team }).
conflict-calendars-hint = Zmieniasz tu tylko własny wybór. Bez wyboru sprawdzane są wszystkie twoje kalendarze oznaczone jako zajęte.
conflict-calendars-saved = Zapisano kalendarze do sprawdzania kolizji.
conflict-calendars-empty = Nie masz zsynchronizowanych kalendarzy. Najpierw dodaj lub zaktualizuj źródło kalendarza.
etf-conflict-calendars-team-help = Ten wybór dotyczy tylko twojej dostępności. Każdy członek zespołu wybiera własne kalendarze.
troubleshoot-legend-working-hours = Godziny pracy członków
troubleshoot-member-outside-hours = { $name } jest poza godzinami pracy
troubleshoot-no-active-members = Ten typ wydarzenia nie ma aktywnych członków zespołu.
form-error-published-fields = Podaj wyświetlaną nazwę i adres opublikowanego kalendarza.
form-error-published-check = Nie udało się odczytać kanału: { $error }. Sprawdź, czy to link subskrypcji ICS.
microsoft-admin-help = Zarejestruj aplikację internetową z dokładnie tym adresem URI przekierowania. Poproś o uprawnienia delegowane Calendars.Read, User.Read i offline_access, nie uprawnienia aplikacji. Każdy użytkownik łączy własne konto. Przepływy niejawne ani klienta publicznego nie są potrzebne.
microsoft-error-consent = Autoryzacja Microsoft nie została ukończona. Spróbuj ponownie i zezwól na odczyt kalendarza, dostęp do profilu oraz dostęp offline.
troubleshoot-member-unavailable = { $name } – niedostępność
error-title-not-allowed = Brak uprawnień
event-types-duplicate-failed = Nie udało się zduplikować typu wydarzenia. Nic nie zmieniono. Spróbuj ponownie.
google-error-heading = Kalendarz Google nie został połączony
form-error-published-name = Wyświetlana nazwa jest wymagana.
source-published-private-link = Prywatny opublikowany kanał
overview-avail-banner-body = Twoje domyślne godziny pracy ustawiono na poniedziałek–piątek, 9:00 AM – 5:00 PM. Są używane, gdy inni dodają cię do dynamicznych spotkań grupowych.
