# FileTree

## 🛠️ Technology Stack

The project is fully containerized using Docker and managed with `docker-compose`. The architecture is composed of three main services:

*   **Backend (`app`):** A high-performance API built with **Rust** and the **Actix Web** framework. It handles all business logic, file management, and database interactions.
*   **Database (`db`):** A **PostgreSQL** database serves as the persistent storage layer for user data, file metadata, and payment information.
*   **Web Server (`web`):** **Nginx** acts as a reverse proxy, directing incoming traffic to the Actix application and efficiently serving static assets.


