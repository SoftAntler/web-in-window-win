import sys
from PySide6.QtWidgets import (QApplication, QMainWindow, QWidget, QVBoxLayout)
from PySide6.QtWebEngineWidgets import QWebEngineView
from PySide6.QtCore import QUrl

# ====================================================================
# === TUTAJ WPISZ LINK, KTÓRY MA WYŚWIETLAĆ APLIKACJA ===
# Zmień poniższy adres na ten, który ma się otwierać.
# Program będzie wyświetlał TYLKO tę jedną stronę.
# ====================================================================
DOCELOWY_URL = "http://localhost:3000"  # <--- ZMIEŃ TEN LINK


# Styl CSS dla ciemnego motywu
DARK_STYLE = """
QWidget {
    background-color: #2b2b2b;
}
"""

class SimpleViewer(QMainWindow):
    def __init__(self):
        super().__init__()

        # --- Ustawienia głównego okna ---
        self.setWindowTitle("Wyświetlacz Strony")
        self.setGeometry(100, 100, 1280, 720)

        # Główne elementy
        self.central_widget = QWidget()
        self.setCentralWidget(self.central_widget)
        
        # Układ, który wypełni całe okno przeglądarką
        self.layout = QVBoxLayout(self.central_widget)
        # Usuwamy marginesy, aby strona dotykała krawędzi okna
        self.layout.setContentsMargins(0, 0, 0, 0)

        # Widok przeglądarki - jedyny element w oknie
        self.browser = QWebEngineView()
        self.browser.setUrl(QUrl(DOCELOWY_URL))

        # Dodajemy przeglądarkę do układu
        self.layout.addWidget(self.browser)

# --- Główna część uruchomieniowa ---
if __name__ == "__main__":
    app = QApplication(sys.argv)
    
    # Ustawienie ciemnego motywu dla całej aplikacji
    app.setStyleSheet(DARK_STYLE)
    
    window = SimpleViewer()
    window.show()
    
    sys.exit(app.exec())