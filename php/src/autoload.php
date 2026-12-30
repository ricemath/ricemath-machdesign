<?php

declare(strict_types=1);

// Load the classes of the package (use this file when you do not use the Composer autoloader).
foreach (['ErrorKind', 'Results', 'MachdesignException', 'Native', 'SettingInfo', 'Settings', 'Machdesign'] as $file) {
    require_once __DIR__ . '/' . $file . '.php';
}
